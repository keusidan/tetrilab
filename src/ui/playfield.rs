use eframe::egui::{self, Color32, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};

use super::widgets::format_time;
use crate::app::TetriLab;
use crate::model::*;

impl TetriLab {
    pub(super) fn tetris_layout(&mut self, ui: &mut Ui) {
        let scale = self.settings.center_scale;
        ui.horizontal_centered(|ui| {
            ui.vertical(|ui| {
                ui.set_width(128.0 * scale);
                ui.add_space(86.0 * scale);
                ui.label(RichText::new("Hold").size(20.0 * scale));
                self.draw_piece_box(
                    ui,
                    self.hold,
                    vec2(118.0 * scale, 82.0 * scale),
                    15.0 * scale,
                );
                ui.add_space(160.0 * scale);
                self.draw_left_stats(ui, scale);
            });
            ui.add_space(18.0 * scale);
            self.draw_board(ui);
            ui.add_space(18.0 * scale);
            ui.vertical(|ui| {
                ui.set_width(132.0 * scale);
                ui.add_space(86.0 * scale);
                ui.label(RichText::new("Next").size(20.0 * scale));
                for piece in self.queue.iter().copied().take(QUEUE_VISIBLE) {
                    self.draw_piece_box(
                        ui,
                        Some(piece),
                        vec2(118.0 * scale, 70.0 * scale),
                        15.0 * scale,
                    );
                    ui.add_space(8.0 * scale);
                }
                ui.add_space(12.0 * scale);
                self.draw_right_stats(ui, scale);
            });
        });
    }

    fn draw_left_stats(&self, ui: &mut Ui, scale: f32) {
        stat_pair(ui, "INPUTS", self.input_count.to_string(), scale);
        stat_pair(
            ui,
            "PIECES",
            format!("{}  {:.2}/S", self.stats.pieces, self.pps()),
            scale,
        );
        stat_pair(ui, "LINES", format!("{}/40", self.stats.lines), scale);
        stat_pair(ui, "TIME", format_time(self.elapsed_play_secs()), scale);
    }

    fn draw_right_stats(&self, ui: &mut Ui, scale: f32) {
        stat_pair(
            ui,
            "CLEAR",
            if self.stats.last_attack.is_empty() {
                "-".to_owned()
            } else {
                self.stats.last_attack.clone()
            },
            scale,
        );
        stat_pair(ui, "ATTACK", self.stats.attack.to_string(), scale);
        stat_pair(
            ui,
            "APP",
            format!(
                "{:.2}",
                if self.stats.pieces == 0 {
                    0.0
                } else {
                    self.stats.attack as f32 / self.stats.pieces as f32
                }
            ),
            scale,
        );
    }

    fn draw_piece_box(&self, ui: &mut Ui, piece: Option<Piece>, size: egui::Vec2, cell: f32) {
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter()
            .rect_filled(rect, 0.0, Color32::from_rgb(12, 12, 14));
        ui.painter().rect_stroke(
            rect,
            0.0,
            Stroke::new(
                (2.0 * self.settings.center_scale).max(1.0),
                Color32::from_gray(180),
            ),
        );
        if let Some(piece) = piece {
            self.paint_piece_in_rect(ui, piece, rect, cell);
        }
    }

    fn paint_piece_in_rect(&self, ui: &mut Ui, piece: Piece, rect: Rect, cell: f32) {
        let blocks = TetriLab::blocks(piece, Rotation::North);
        let min_x = blocks.iter().map(|(x, _)| *x).min().unwrap_or(0);
        let max_x = blocks.iter().map(|(x, _)| *x).max().unwrap_or(0);
        let min_y = blocks.iter().map(|(_, y)| *y).min().unwrap_or(0);
        let max_y = blocks.iter().map(|(_, y)| *y).max().unwrap_or(0);
        let piece_w = (max_x - min_x + 1) as f32 * cell;
        let piece_h = (max_y - min_y + 1) as f32 * cell;
        let origin = pos2(
            rect.left() + (rect.width() - piece_w) * 0.5,
            rect.top() + (rect.height() - piece_h) * 0.5,
        );

        for (x, y) in blocks {
            let block_rect = Rect::from_min_size(
                pos2(
                    origin.x + (x - min_x) as f32 * cell,
                    origin.y + (y - min_y) as f32 * cell,
                ),
                vec2(cell, cell),
            );
            self.draw_cell_mino(
                ui.painter(),
                block_rect.shrink((1.2 * self.settings.center_scale).max(0.8)),
                Cell::Piece(piece),
                false,
            );
        }
    }
}

fn stat_pair(ui: &mut Ui, label: &str, value: String, scale: f32) {
    ui.label(RichText::new(label).size(12.0 * scale));
    ui.label(RichText::new(value).size(20.0 * scale));
}
