use eframe::egui;

use crate::app::TetriLab;
use crate::i18n::{Text, tr};

impl TetriLab {
    pub(super) fn solver_log_window(&mut self, ctx: &egui::Context) {
        if !self.solver_log_open {
            return;
        }
        let language = self.settings.language;
        let running = self.solver_is_running();
        let builder = egui::ViewportBuilder::default()
            .with_title(tr(language, Text::SolverLog))
            .with_inner_size([620.0, 640.0])
            .with_min_inner_size([420.0, 260.0]);
        let close_requested = ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("tetrilab_solver_log"),
            builder,
            |viewport_ctx, _class| {
                let close = viewport_ctx.input(|input| input.viewport().close_requested());
                egui::CentralPanel::default().show(viewport_ctx, |ui| {
                    if running {
                        ui.spinner();
                        ui.label("Searching...");
                        ui.separator();
                    }
                    if !self.solver_result_files.is_empty() {
                        ui.label("solution-finder result files");
                        if ui.button("Copy all paths").clicked() {
                            ui.ctx().copy_text(self.solver_result_files.join("\n"));
                        }
                        for path in &self.solver_result_files {
                            ui.horizontal(|ui| {
                                if ui.button("Copy path").clicked() {
                                    ui.ctx().copy_text(path.clone());
                                }
                                ui.monospace(path);
                            });
                        }
                        ui.separator();
                    }
                    ui.text_edit_multiline(&mut self.solver_text);
                });
                close
            },
        );
        if close_requested {
            self.solver_log_open = false;
        }
    }
}
