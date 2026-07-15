use super::*;

impl TetriLab {
    pub(crate) fn draw_board(&mut self, ui: &mut Ui) {
        let cell = 28.0 * self.settings.center_scale;
        let board_size = vec2(self.width as f32 * cell, self.height as f32 * cell);
        let (rect, _) = ui.allocate_exact_size(board_size, Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        self.paint_board(&painter, rect, cell);

        let pointer_state = ui.input(|i| {
            (
                i.pointer.button_down(PointerButton::Primary)
                    || i.pointer.button_down(PointerButton::Secondary),
                i.pointer.button_down(PointerButton::Secondary)
                    || i.modifiers.ctrl
                    || i.modifiers.command,
                i.pointer.interact_pos(),
            )
        });
        let (pointer_down, erase, pointer_pos) = pointer_state;

        if !pointer_down {
            self.edit_stroke_active = false;
            self.comp_stroke.clear();
            self.comp_stroke_done = false;
            self.comp_transformed_cells.clear();
            return;
        }

        if let Some(pos) = pointer_pos.filter(|pos| rect.contains(*pos)) {
            let x = ((pos.x - rect.left()) / cell).floor() as i32;
            let y = ((pos.y - rect.top()) / cell).floor() as i32;
            if x >= 0 && y >= 0 && x < self.width as i32 && y < self.height as i32 {
                if !self.edit_stroke_active {
                    self.push_history();
                    self.comp_stroke.clear();
                    self.comp_stroke_done = false;
                    self.comp_transformed_cells.clear();
                    self.edit_stroke_active = true;
                }
                self.paint_editor_cell(x as usize, y as usize, erase);
            }
        }
    }

    pub(crate) fn paint_editor_cell(&mut self, x: usize, y: usize, erase: bool) {
        // A converted cell no longer has the selected colour, but it is still part of
        // this stroke. Do not treat a stationary pointer as another paint operation.
        if self.settings.comp_enabled
            && self
                .comp_stroke
                .iter()
                .any(|(stroke_x, stroke_y, _)| *stroke_x == x && *stroke_y == y)
        {
            return;
        }
        let draw_cell = if erase {
            Cell::Empty
        } else if self.highlight_mode {
            Cell::Highlight
        } else {
            self.selected_cell
        };
        if self.board[self.idx(x, y)] == draw_cell {
            return;
        }
        self.set_cell(x, y, draw_cell);
        if self.settings.comp_enabled
            && self.comp_stroke_done
            && matches!(draw_cell, Cell::Piece(_) | Cell::Garbage)
        {
            let transformed = std::mem::take(&mut self.comp_transformed_cells);
            for (cx, cy, cell) in transformed {
                self.set_cell(cx, cy, cell);
            }
            return;
        }
        if self.settings.comp_enabled
            && !self.comp_stroke_done
            && matches!(draw_cell, Cell::Piece(_) | Cell::Garbage)
        {
            self.push_comp_cell(x, y, draw_cell);
        }
    }

    pub(crate) fn push_comp_cell(&mut self, x: usize, y: usize, original: Cell) {
        if self
            .comp_stroke
            .iter()
            .any(|(sx, sy, _)| *sx == x && *sy == y)
        {
            return;
        }
        self.comp_stroke.push((x, y, original));
        let chunk_start = (self.comp_stroke.len() - 1) / 4 * 4;
        if self.comp_stroke.len() - chunk_start == 4 {
            let chunk = self.comp_stroke[chunk_start..chunk_start + 4].to_vec();
            let cells = chunk
                .iter()
                .map(|(cx, cy, _)| (*cx as i32, *cy as i32))
                .collect::<Vec<_>>();
            if let Some(piece) = classify_shape(&cells) {
                self.comp_transformed_cells = chunk.clone();
                for (cx, cy, _) in chunk {
                    self.set_cell(cx, cy, Cell::Piece(piece));
                }
            } else {
                for (cx, cy, cell) in chunk {
                    self.set_cell(cx, cy, cell);
                }
            }
            self.comp_stroke_done = true;
        }
    }

    pub(crate) fn paint_board(&self, painter: &Painter, rect: Rect, cell: f32) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(18, 20, 24));
        for y in 0..self.height {
            for x in 0..self.width {
                let r = Rect::from_min_size(
                    pos2(rect.left() + x as f32 * cell, rect.top() + y as f32 * cell),
                    vec2(cell, cell),
                );
                painter.rect_stroke(r, 0.0, Stroke::new(1.0_f32, Color32::from_gray(42)));
                let c = self.board[self.idx(x, y)];
                if c != Cell::Empty {
                    self.draw_cell_mino(painter, r.shrink(1.5), c, false);
                }
            }
        }

        if self.play_mode
            && let Some(active) = &self.active
        {
            if self.settings.ghost_piece {
                let mut ghost = active.clone();
                while !self.collides(&ActivePiece {
                    y: ghost.y + 1,
                    ..ghost.clone()
                }) {
                    ghost.y += 1;
                }
                for (x, y) in Self::active_cells(&ghost) {
                    if y >= 0 {
                        let r = Rect::from_min_size(
                            pos2(rect.left() + x as f32 * cell, rect.top() + y as f32 * cell),
                            vec2(cell, cell),
                        );
                        if !self.assets.paint_skin(
                            painter,
                            r.shrink(1.5),
                            Cell::Piece(ghost.piece),
                            true,
                        ) {
                            painter.rect_stroke(
                                r.shrink(3.0),
                                1.0,
                                Stroke::new(2.0_f32, Color32::from_white_alpha(70)),
                            );
                        }
                    }
                }
            }
            for (x, y) in Self::active_cells(active) {
                if y >= 0 {
                    let r = Rect::from_min_size(
                        pos2(rect.left() + x as f32 * cell, rect.top() + y as f32 * cell),
                        vec2(cell, cell),
                    );
                    self.draw_cell_mino(painter, r.shrink(1.5), Cell::Piece(active.piece), false);
                }
            }
        }

        for &(x, y, piece) in &self.solver_solution {
            if x >= self.width || y >= self.height {
                continue;
            }
            let r = Rect::from_min_size(
                pos2(rect.left() + x as f32 * cell, rect.top() + y as f32 * cell),
                vec2(cell, cell),
            );
            let color = self.cell_color(Cell::Piece(piece));
            let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 82);
            let stroke = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 220);
            painter.rect_filled(r.shrink(2.5), 2.0, fill);
            painter.rect_stroke(r.shrink(2.5), 2.0, Stroke::new(2.0_f32, stroke));
        }
    }

    pub(crate) fn draw_cell_mino(&self, painter: &Painter, rect: Rect, cell: Cell, ghost: bool) {
        if !self.assets.paint_skin(painter, rect, cell, ghost) {
            draw_mino(
                painter,
                rect,
                self.cell_color(cell),
                cell == Cell::Highlight,
            );
        }
    }

    pub(crate) fn cell_color(&self, cell: Cell) -> Color32 {
        if let Some(color) = self.assets.skin_color(cell) {
            return color;
        }
        let palette = [
            (0, 202, 255),
            (60, 98, 255),
            (255, 154, 43),
            (250, 214, 42),
            (76, 210, 72),
            (184, 78, 255),
            (255, 67, 79),
            (126, 132, 145),
            (255, 255, 255),
        ];
        let (r, g, b) = match cell {
            Cell::Piece(Piece::I) => palette[0],
            Cell::Piece(Piece::J) => palette[1],
            Cell::Piece(Piece::L) => palette[2],
            Cell::Piece(Piece::O) => palette[3],
            Cell::Piece(Piece::S) => palette[4],
            Cell::Piece(Piece::T) => palette[5],
            Cell::Piece(Piece::Z) => palette[6],
            Cell::Garbage => palette[7],
            Cell::Highlight => palette[8],
            Cell::Empty => (0, 0, 0),
        };
        Color32::from_rgb(r, g, b)
    }
}
