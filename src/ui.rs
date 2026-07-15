use eframe::egui;

use crate::app::TetriLab;

mod header;
mod key_config;
mod left_panel;
mod playfield;
mod right_panel;
mod solver_log;
mod solver_patterns;
mod widgets;

impl eframe::App for TetriLab {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_solver();
        if self.solver_is_running() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        } else {
            self.handle_shortcuts(ctx);
            self.handle_input_repeats(ctx);
            self.tick_gravity(ctx);
        }
        if self.play_started_at.is_some() || self.solver_is_running() {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            self.top_header(ui);
        });

        egui::SidePanel::left("left")
            .resizable(true)
            .default_width(265.0)
            .show_animated(ctx, self.settings.left_panel_open, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| self.left_panel(ui));
            });

        egui::SidePanel::right("right")
            .resizable(true)
            .default_width(300.0)
            .show_animated(ctx, self.settings.right_panel_open, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| self.right_panel(ui));
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::both()
                .auto_shrink([false, false])
                .show(ui, |ui| self.tetris_layout(ui));
        });

        self.key_config_window(ctx);
        self.solver_log_window(ctx);
        self.solver_patterns_window(ctx);
        self.solver_pattern_view_window(ctx);
    }
}
