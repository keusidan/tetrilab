use eframe::egui::{self, Color32, Ui};

use crate::app::{KeyBindingTarget, TetriLab};
use crate::i18n::{Text, tr};
use crate::model::KeyBindings;

impl TetriLab {
    pub(super) fn key_config_window(&mut self, ctx: &egui::Context) {
        if !self.key_config_open {
            return;
        }
        let language = self.settings.language;
        let builder = egui::ViewportBuilder::default()
            .with_title(tr(language, Text::KeyConfig))
            .with_inner_size([460.0, 360.0])
            .with_min_inner_size([400.0, 320.0])
            .with_resizable(false);
        let close_requested = ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("tetrilab_key_config"),
            builder,
            |viewport_ctx, _class| {
                let mut close = viewport_ctx.input(|input| input.viewport().close_requested());
                self.capture_pending_key_binding(viewport_ctx);
                egui::CentralPanel::default().show(viewport_ctx, |ui| {
                    self.key_config_ui(ui);
                    ui.separator();
                    if ui.button(tr(language, Text::Close)).clicked() {
                        close = true;
                    }
                });
                close
            },
        );
        if close_requested {
            self.key_config_open = false;
            self.pending_key_binding = None;
        }
    }

    fn key_config_ui(&mut self, ui: &mut Ui) {
        let language = self.settings.language;
        self.key_binding_row(
            ui,
            tr(language, Text::MoveLeft),
            KeyBindingTarget::MoveLeft,
            self.settings.key_bindings.move_left.label().to_owned(),
        );
        self.key_binding_row(
            ui,
            tr(language, Text::MoveRight),
            KeyBindingTarget::MoveRight,
            self.settings.key_bindings.move_right.label().to_owned(),
        );
        self.key_binding_row(
            ui,
            tr(language, Text::SoftDrop),
            KeyBindingTarget::SoftDrop,
            self.settings.key_bindings.soft_drop.label().to_owned(),
        );
        self.key_binding_row(
            ui,
            tr(language, Text::HardDrop),
            KeyBindingTarget::HardDrop,
            self.settings.key_bindings.hard_drop.label().to_owned(),
        );
        self.key_binding_row(
            ui,
            tr(language, Text::Cw),
            KeyBindingTarget::RotateCw,
            self.settings.key_bindings.rotate_cw.label().to_owned(),
        );
        self.key_binding_row(
            ui,
            tr(language, Text::Ccw),
            KeyBindingTarget::RotateCcw,
            self.settings.key_bindings.rotate_ccw.label().to_owned(),
        );
        self.key_binding_row(
            ui,
            tr(language, Text::Rotate180),
            KeyBindingTarget::Rotate180,
            self.settings.key_bindings.rotate_180.label().to_owned(),
        );
        self.key_binding_row(
            ui,
            tr(language, Text::Hold),
            KeyBindingTarget::Hold,
            self.settings.key_bindings.hold.label().to_owned(),
        );
        if ui.button(tr(language, Text::ResetKeys)).clicked() {
            self.settings.key_bindings = KeyBindings::default();
            self.pending_key_binding = None;
            self.save_settings();
        }
    }

    fn key_binding_row(
        &mut self,
        ui: &mut Ui,
        label: &str,
        target: KeyBindingTarget,
        current: String,
    ) {
        let language = self.settings.language;
        ui.horizontal(|ui| {
            ui.label(label);
            ui.monospace(current);
            if self.pending_key_binding == Some(target) {
                ui.colored_label(
                    Color32::from_rgb(255, 214, 78),
                    tr(language, Text::PressKey),
                );
                if ui.button(tr(language, Text::Cancel)).clicked() {
                    self.pending_key_binding = None;
                }
            } else if ui.button(tr(language, Text::Change)).clicked() {
                self.pending_key_binding = Some(target);
            }
        });
    }
}
