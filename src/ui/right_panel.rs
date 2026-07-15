use eframe::egui::Ui;

use crate::app::TetriLab;

mod asset_settings;
mod play;
mod solver_settings;

impl TetriLab {
    pub(super) fn right_panel(&mut self, ui: &mut Ui) {
        let solver_running = self.solver_is_running();
        self.right_play_section(ui, solver_running);
        self.right_solver_section(ui, solver_running);
        self.right_settings_section(ui);
    }
}
