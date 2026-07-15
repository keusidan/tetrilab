use super::*;

impl TetriLab {
    pub(crate) fn hard_drop(&mut self) {
        if self.active.is_none() {
            return;
        }
        self.push_history();
        while self.try_move(0, 1) {}
        self.lock_started_at = None;
        self.lock_active();
    }

    pub(crate) fn lock_active(&mut self) {
        let Some(active) = self.active.take() else {
            return;
        };
        let mut locked_any_visible = false;
        for (x, y) in Self::active_cells(&active) {
            if x >= 0 && y >= 0 && x < self.width as i32 && y < self.height as i32 {
                self.set_cell(x as usize, y as usize, Cell::Piece(active.piece));
                locked_any_visible = true;
            }
        }
        if !locked_any_visible {
            self.stats.top_out = true;
        }
        self.stats.pieces += 1;
        let spin = self.spin_label(&active);
        let cleared = self.clear_full_lines();
        self.score_clear(cleared, spin);
        if self.stats.top_out {
            self.status = "TOP OUT".to_owned();
            self.assets.play_sfx("topout", self.settings.volume);
            self.lock_started_at = None;
            self.stop_play_timer();
        } else {
            self.lock_started_at = None;
            self.spawn_next();
        }
    }

    pub(crate) fn spin_label(&self, active: &ActivePiece) -> Option<&'static str> {
        if !active.last_rotate {
            return None;
        }
        if active.piece != Piece::T {
            if self.settings.rotation_system == RotationSystem::AllSpinTetrio
                && self.is_all_spin_immobile(active)
            {
                return Some(match active.piece {
                    Piece::I => "I-SPIN",
                    Piece::J => "J-SPIN",
                    Piece::L => "L-SPIN",
                    Piece::O => "O-SPIN",
                    Piece::S => "S-SPIN",
                    Piece::Z => "Z-SPIN",
                    Piece::T => unreachable!(),
                });
            }
            return None;
        }
        let cx = active.x + 1;
        let cy = active.y + 1;
        let corners = [
            (cx - 1, cy - 1),
            (cx + 1, cy - 1),
            (cx - 1, cy + 1),
            (cx + 1, cy + 1),
        ];
        let occupied = corners
            .iter()
            .filter(|&&(x, y)| {
                x < 0
                    || x >= self.width as i32
                    || y < 0
                    || y >= self.height as i32
                    || self.cell(x, y) != Cell::Empty
            })
            .count();
        if occupied >= 3 {
            Some("T-SPIN")
        } else if occupied == 2 {
            Some("T-SPIN MINI")
        } else {
            None
        }
    }

    fn is_all_spin_immobile(&self, active: &ActivePiece) -> bool {
        [(-1, 0), (1, 0), (0, 1)].iter().all(|&(dx, dy)| {
            self.collides(&ActivePiece {
                x: active.x + dx,
                y: active.y + dy,
                ..active.clone()
            })
        })
    }

    pub(crate) fn clear_full_lines(&mut self) -> usize {
        let mut kept = Vec::with_capacity(self.board.len());
        let mut cleared = 0;
        for y in 0..self.height {
            let row = &self.board[y * self.width..(y + 1) * self.width];
            let full = row
                .iter()
                .all(|c| matches!(c, Cell::Piece(_) | Cell::Garbage));
            if full {
                cleared += 1;
            } else {
                kept.extend_from_slice(row);
            }
        }
        if cleared > 0 {
            let mut new_board = vec![Cell::Empty; cleared * self.width];
            new_board.append(&mut kept);
            if self.settings.clear_highlights_with_lines {
                new_board.iter_mut().for_each(|c| {
                    if *c == Cell::Highlight {
                        *c = Cell::Empty;
                    }
                });
            }
            self.board = new_board;
            if self.mode == Mode::FourWide {
                self.reinforce_wide_walls();
            }
        }
        cleared
    }

    pub(crate) fn score_clear(&mut self, cleared: usize, spin: Option<&str>) {
        let combo_was_active = self.stats.combo >= 0;
        self.stats.lines += cleared as u32;
        self.stats.perfect_clear = self.board.iter().all(|c| *c == Cell::Empty);
        if cleared == 0 {
            self.stats.combo = -1;
            self.stats.last_attack = spin.unwrap_or("DROP").to_owned();
            if self.mode == Mode::FourWide && combo_was_active {
                self.stats.top_out = true;
                self.stop_play_timer();
                self.status = "TOP OUT".to_owned();
            }
            self.maybe_raise_cheese(cleared, combo_was_active);
            return;
        }
        self.stats.combo += 1;
        let difficult = spin.is_some() || cleared == 4;
        let mut attack = match (spin, cleared) {
            (Some("T-SPIN"), 1) => 2,
            (Some("T-SPIN"), 2) => 4,
            (Some("T-SPIN"), 3) => 6,
            (Some("T-SPIN MINI"), 1) => 1,
            (Some(label), 1) if label.ends_with("-SPIN") => 2,
            (Some(label), 2) if label.ends_with("-SPIN") => 4,
            (Some(label), 3) if label.ends_with("-SPIN") => 6,
            (_, 4) => 4,
            (_, n) => n.saturating_sub(1) as u32,
        };
        if difficult && self.stats.b2b {
            attack += 1;
        }
        if self.stats.combo > 1 {
            attack += (self.stats.combo / 2) as u32;
        }
        if self.stats.perfect_clear {
            attack += 10;
        }
        self.stats.attack += attack;
        self.stats.b2b = difficult || (self.stats.b2b && cleared > 0);
        let clear_name = format!("LINE x{cleared}");
        self.stats.last_attack = match spin {
            Some(label) => format!("{label} {clear_name} +{attack}"),
            None => format!("{clear_name} +{attack}"),
        };
        if self.stats.perfect_clear {
            self.stats.last_attack.push_str(" BOARD CLEAR");
        }
        let sound = if self.stats.perfect_clear {
            "allclear"
        } else if spin.is_some() {
            "clearspin"
        } else if cleared == 4 {
            "clearquad"
        } else {
            "clearline"
        };
        self.assets.play_sfx(sound, self.settings.volume);
        self.maybe_raise_cheese(cleared, combo_was_active);
    }

    pub(crate) fn hold(&mut self) {
        if !self.can_hold && !self.settings.infinite_hold {
            return;
        }
        let Some(active) = self.active.take() else {
            return;
        };
        self.push_history();
        let next_piece = self.hold.replace(active.piece);
        if let Some(piece) = next_piece {
            self.active = Some(ActivePiece {
                piece,
                x: self.width as i32 / 2 - 2,
                y: 0,
                rot: Rotation::North,
                last_rotate: false,
            });
        } else {
            self.spawn_next();
        }
        if self.mode == Mode::Master && self.active.is_some() {
            self.apply_20g_gravity();
            self.reset_master_lock_tracking();
        }
        self.can_hold = false;
        self.sync_text_fields();
        self.status = "Hold".to_owned();
    }
}
