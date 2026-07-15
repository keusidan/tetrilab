use eframe::egui::{self, Ui};

use crate::app::TetriLab;
use crate::i18n::{Text, tr};

impl TetriLab {
    pub(super) fn right_play_section(&mut self, ui: &mut Ui, solver_running: bool) {
        let language = self.settings.language;
        ui.heading(tr(language, Text::Play));
        ui.horizontal(|ui| {
            ui.label(if self.play_mode {
                tr(language, Text::PlayMode)
            } else {
                tr(language, Text::EditMode)
            });
            if self.play_mode {
                if ui
                    .add_enabled(
                        !solver_running,
                        egui::Button::new(tr(language, Text::StopPlay)),
                    )
                    .clicked()
                {
                    self.stop_play();
                }
            } else if ui
                .add_enabled(
                    !solver_running,
                    egui::Button::new(tr(language, Text::StartPlay)),
                )
                .clicked()
            {
                self.start_play();
            }
            if ui
                .add_enabled(
                    !solver_running,
                    egui::Button::new(tr(language, Text::Reset)),
                )
                .clicked()
            {
                self.reset_game();
            }
            if ui
                .add_enabled(
                    !solver_running,
                    egui::Button::new(tr(language, Text::ResetStats)),
                )
                .clicked()
            {
                self.reset_play_stats();
            }
        });
        self.right_move_buttons(ui, solver_running);
        self.right_rotation_buttons(ui, solver_running);
        ui.checkbox(
            &mut self.settings.ghost_piece,
            tr(language, Text::GhostPiece),
        );
        ui.checkbox(
            &mut self.settings.infinite_hold,
            tr(language, Text::InfiniteHold),
        );
        ui.separator();
        ui.heading(tr(language, Text::HistoryShare));
        ui.horizontal(|ui| {
            if ui.button(tr(language, Text::Undo)).clicked() {
                self.undo();
            }
            if ui.button(tr(language, Text::Redo)).clicked() {
                self.redo();
            }
            if ui.button(tr(language, Text::Copy)).clicked() {
                self.copy_state_to_clipboard();
            }
            if ui.button(tr(language, Text::Paste)).clicked() {
                self.paste_state_from_clipboard();
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr(language, Text::ExportJpeg)).clicked() {
                self.export_board_jpeg();
            }
            if ui.button(tr(language, Text::ExportGif)).clicked() {
                self.export_history_gif();
            }
            if ui.button(tr(language, Text::CopyFumen)).clicked() {
                self.copy_board_fumen(ui.ctx());
            }
            if ui.button(tr(language, Text::SaveFumen)).clicked() {
                self.save_board_fumen();
            }
        });
        ui.text_edit_multiline(&mut self.state_text);
        ui.separator();
    }

    fn right_move_buttons(&mut self, ui: &mut Ui, solver_running: bool) {
        let language = self.settings.language;
        ui.horizontal(|ui| {
            if enabled_button(
                ui,
                self.play_mode,
                solver_running,
                tr(language, Text::LeftButton),
            ) {
                self.play_move(-1, 0);
            }
            if enabled_button(
                ui,
                self.play_mode,
                solver_running,
                tr(language, Text::RightButton),
            ) {
                self.play_move(1, 0);
            }
            if enabled_button(
                ui,
                self.play_mode,
                solver_running,
                tr(language, Text::DownButton),
            ) {
                self.play_soft_drop();
            }
            if enabled_button(
                ui,
                self.play_mode,
                solver_running,
                tr(language, Text::HardDrop),
            ) {
                self.play_hard_drop();
            }
        });
    }

    fn right_rotation_buttons(&mut self, ui: &mut Ui, solver_running: bool) {
        let language = self.settings.language;
        ui.horizontal(|ui| {
            if enabled_button(ui, self.play_mode, solver_running, tr(language, Text::Cw)) {
                self.play_rotate(1);
            }
            if enabled_button(ui, self.play_mode, solver_running, tr(language, Text::Ccw)) {
                self.play_rotate(-1);
            }
            if enabled_button(ui, self.play_mode, solver_running, "180") {
                self.play_rotate(2);
            }
            if enabled_button(ui, self.play_mode, solver_running, tr(language, Text::Hold)) {
                self.play_hold();
            }
        });
    }
}

fn enabled_button(ui: &mut Ui, play_mode: bool, solver_running: bool, label: &str) -> bool {
    ui.add_enabled(play_mode && !solver_running, egui::Button::new(label))
        .clicked()
}
