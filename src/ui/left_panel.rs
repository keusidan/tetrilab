use eframe::egui::{self, Color32, Sense, Stroke, Ui, vec2};

use crate::app::TetriLab;
use crate::i18n::{Text, tr};
use crate::model::*;
mod import;
mod queue_bag;

impl TetriLab {
    pub(super) fn left_panel(&mut self, ui: &mut Ui) {
        let language = self.settings.language;
        ui.heading(tr(language, Text::Editor));
        ui.horizontal_wrapped(|ui| {
            for cell in [
                Cell::Piece(Piece::I),
                Cell::Piece(Piece::J),
                Cell::Piece(Piece::L),
                Cell::Piece(Piece::O),
                Cell::Piece(Piece::S),
                Cell::Piece(Piece::T),
                Cell::Piece(Piece::Z),
                Cell::Garbage,
                Cell::Highlight,
            ] {
                let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                self.draw_cell_mino(ui.painter(), rect.shrink(2.0), cell, false);
                if self.selected_cell == cell {
                    ui.painter()
                        .rect_stroke(rect, 2.0, Stroke::new(2.0_f32, Color32::WHITE));
                }
                if resp.clicked() {
                    self.selected_cell = cell;
                    self.highlight_mode = cell == Cell::Highlight;
                }
            }
        });
        ui.checkbox(&mut self.highlight_mode, tr(language, Text::HighlightMode));
        if ui
            .checkbox(&mut self.settings.comp_enabled, tr(language, Text::Comp))
            .changed()
        {
            self.save_settings();
        }
        ui.horizontal(|ui| {
            if ui.button(tr(language, Text::Clear)).clicked() {
                self.push_history();
                self.board.fill(Cell::Empty);
            }
            if ui.button(tr(language, Text::ClearLines)).clicked() {
                self.push_history();
                let n = self.clear_full_lines();
                self.status = format!("{}: {n}", tr(language, Text::ClearedLines));
            }
        });
        ui.horizontal(|ui| {
            if ui.button(tr(language, Text::ShiftUp)).clicked() {
                self.shift_board(-1);
            }
            if ui.button(tr(language, Text::ShiftDown)).clicked() {
                self.shift_board(1);
            }
        });
        ui.horizontal(|ui| {
            if ui.button(tr(language, Text::RollLeft)).clicked() {
                self.roll_board(-1);
            }
            if ui.button(tr(language, Text::RollRight)).clicked() {
                self.roll_board(1);
            }
            if ui.button(tr(language, Text::Mirror)).clicked() {
                self.mirror_board();
            }
        });
        ui.separator();
        ui.heading(tr(language, Text::Modes));
        let mode_before = self.mode;
        egui::ComboBox::from_id_source("training_mode")
            .selected_text(match self.mode {
                Mode::Training => tr(language, Text::TrainingMode),
                Mode::Cheese => tr(language, Text::CheeseMode),
                Mode::FourWide => tr(language, Text::FourMode),
                Mode::Master => tr(language, Text::MasterMode),
                Mode::PerfectClear => tr(language, Text::PcMode),
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.mode,
                    Mode::Training,
                    tr(language, Text::TrainingMode),
                );
                ui.selectable_value(&mut self.mode, Mode::Cheese, tr(language, Text::CheeseMode));
                ui.selectable_value(&mut self.mode, Mode::FourWide, tr(language, Text::FourMode));
                ui.selectable_value(&mut self.mode, Mode::Master, tr(language, Text::MasterMode));
                ui.selectable_value(
                    &mut self.mode,
                    Mode::PerfectClear,
                    tr(language, Text::PcMode),
                );
            });
        if self.mode != mode_before {
            self.apply_mode_template();
        }
        if self.mode == Mode::PerfectClear {
            ui.horizontal(|ui| {
                let prev_pc_goal = self.pc_goal;
                let response = ui.add(
                    egui::DragValue::new(&mut self.pc_goal)
                        .range(1..=7)
                        .prefix("Clear "),
                );
                self.pc_goal = self.pc_goal.clamp(1, 7);
                if response.changed() && self.pc_goal != prev_pc_goal {
                    self.configure_pc_queue();
                }
                ui.label(format!(
                    "{} {}",
                    tr(language, Text::BagLeft),
                    self.pc_bag_left
                ));
            });
        }
        if self.mode == Mode::Cheese {
            self.cheese_options_panel(ui);
        }
        ui.separator();
        self.queue_bag_panel(ui);
        ui.separator();
        self.import_panel(ui);
    }

    fn cheese_options_panel(&mut self, ui: &mut Ui) {
        let language = self.settings.language;
        let settings_before = self.settings.clone();
        ui.separator();
        ui.label(tr(language, Text::CheeseOptions));
        ui.checkbox(
            &mut self.settings.cheese_auto_enabled,
            tr(language, Text::AutoCheese),
        );
        ui.add(
            egui::Slider::new(&mut self.settings.cheese_hole_change_percent, 0.0..=100.0)
                .text(tr(language, Text::HoleChangeChance)),
        );
        ui.add(
            egui::Slider::new(&mut self.settings.cheese_rise_rows, 0..=10)
                .text(tr(language, Text::RiseRows)),
        );
        ui.label(tr(language, Text::HoleColumn));
        self.normalize_cheese_hole_columns();
        ui.horizontal_wrapped(|ui| {
            for x in 0..self.width {
                let enabled = self.settings.cheese_hole_columns[x];
                let (rect, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
                let fill = if enabled {
                    Color32::from_rgb(26, 29, 34)
                } else {
                    Color32::from_rgb(88, 88, 88)
                };
                ui.painter().rect_filled(rect, 1.0, fill);
                ui.painter().rect_stroke(
                    rect,
                    1.0,
                    Stroke::new(
                        1.5_f32,
                        if enabled {
                            Color32::from_rgb(255, 255, 255)
                        } else {
                            Color32::from_rgb(150, 150, 150)
                        },
                    ),
                );
                if !enabled {
                    ui.painter().line_segment(
                        [rect.left_top(), rect.right_bottom()],
                        Stroke::new(1.5_f32, Color32::from_rgb(190, 80, 80)),
                    );
                }
                if resp.clicked() {
                    self.settings.cheese_hole_columns[x] = !enabled;
                    self.normalize_cheese_hole_columns();
                    self.cheese_hole = self.first_allowed_cheese_hole();
                }
            }
        });
        if self.settings != settings_before {
            self.normalize_cheese_hole_columns();
            self.save_settings();
        }
    }
}
