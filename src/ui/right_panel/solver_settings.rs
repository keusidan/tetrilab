use eframe::egui::{self, Ui};

use crate::app::TetriLab;
use crate::i18n::{Text, tr};
use crate::model::*;

use super::super::widgets::handling_slider;

impl TetriLab {
    pub(super) fn right_solver_section(&mut self, ui: &mut Ui, solver_running: bool) {
        let language = self.settings.language;
        ui.heading(tr(language, Text::Solver));
        let settings_before = self.settings.clone();
        egui::ComboBox::from_label(tr(language, Text::SolverScope))
            .selected_text(match self.settings.solver_scope {
                SolverScope::CurrentNext => tr(language, Text::CurrentNext),
                SolverScope::AllSevenBag => tr(language, Text::AllSevenBag),
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.settings.solver_scope,
                    SolverScope::CurrentNext,
                    tr(language, Text::CurrentNext),
                );
                ui.selectable_value(
                    &mut self.settings.solver_scope,
                    SolverScope::AllSevenBag,
                    tr(language, Text::AllSevenBag),
                );
            });
        if self.settings != settings_before {
            self.save_settings();
        }
        ui.add(
            egui::DragValue::new(&mut self.solver_target_lines)
                .range(0..=20)
                .prefix(format!("{} ", tr(language, Text::TargetLines))),
        );
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    !solver_running,
                    egui::Button::new(tr(language, Text::CheckAllClear)),
                )
                .clicked()
            {
                self.check_all_clear_exists();
            }
            if ui
                .add_enabled(
                    !solver_running,
                    egui::Button::new(tr(language, Text::FindBoardClear)),
                )
                .clicked()
            {
                self.run_pc_solver();
            }
            if ui.button(tr(language, Text::SolverLog)).clicked() {
                self.solver_log_open = true;
            }
            if ui
                .add_enabled(
                    !self.solver_result_patterns.is_empty(),
                    egui::Button::new(tr(language, Text::ViewPatterns)),
                )
                .clicked()
            {
                self.solver_patterns_open = true;
            }
        });
        ui.separator();
    }

    pub(super) fn right_settings_section(&mut self, ui: &mut Ui) {
        let language = self.settings.language;
        ui.heading(tr(language, Text::Settings));
        let settings_before = self.settings.clone();
        ui.add(
            egui::Slider::new(&mut self.settings.center_scale, 0.6..=1.6)
                .step_by(0.05)
                .text(tr(language, Text::CenterScale)),
        );
        handling_slider(
            ui,
            tr(language, Text::ArrMs),
            &mut self.settings.arr_frames,
            0.0..=10.0,
            true,
        );
        handling_slider(
            ui,
            tr(language, Text::DasMs),
            &mut self.settings.das_frames,
            1.0..=20.0,
            true,
        );
        handling_slider(
            ui,
            tr(language, Text::Dcd),
            &mut self.settings.dcd_frames,
            0.0..=20.0,
            true,
        );
        self.right_sdf_setting(ui);
        ui.add(
            egui::Slider::new(&mut self.settings.input_buffer_ms, 0..=300)
                .text(tr(language, Text::InputBuffer)),
        );
        ui.add(
            egui::Slider::new(&mut self.settings.lock_delay_ms, 0..=1000)
                .text(tr(language, Text::LockDelay)),
        );
        self.right_priority_setting(ui);
        ui.checkbox(
            &mut self.settings.das_cancel,
            tr(language, Text::DasCancellation),
        );
        ui.checkbox(
            &mut self.settings.auto_shuffle_on_paste,
            tr(language, Text::ShuffleOnPaste),
        );
        ui.checkbox(
            &mut self.settings.clear_highlights_with_lines,
            tr(language, Text::ClearHighlightsWithLines),
        );
        ui.checkbox(
            &mut self.settings.mirror_queue_hold,
            tr(language, Text::MirrorQueueHold),
        );
        self.right_asset_settings(ui);
        ui.add(
            egui::Slider::new(&mut self.settings.volume, 0.0..=1.0)
                .text(tr(language, Text::SoundVolume)),
        );
        ui.label(tr(language, Text::SoundEvents));
        ui.separator();
        self.right_rotation_setting(ui);
        if ui.button(tr(language, Text::OpenKeyConfig)).clicked() {
            self.key_config_open = true;
        }
        if self.settings != settings_before {
            self.save_settings();
        }
    }

    fn right_sdf_setting(&mut self, ui: &mut Ui) {
        let language = self.settings.language;
        ui.horizontal(|ui| {
            ui.label(tr(language, Text::Sdf));
            ui.add_enabled(
                !self.settings.sdf_infinite,
                egui::Slider::new(&mut self.settings.sdf_multiplier, 1.0..=41.0)
                    .step_by(1.0)
                    .show_value(false),
            );
            ui.checkbox(&mut self.settings.sdf_infinite, "∞");
            ui.monospace(if self.settings.sdf_infinite {
                "∞ X".to_owned()
            } else {
                format!("{:.0} X", self.settings.sdf_multiplier)
            });
        });
    }

    fn right_priority_setting(&mut self, ui: &mut Ui) {
        let language = self.settings.language;
        egui::ComboBox::from_label(tr(language, Text::SimultaneousPriority))
            .selected_text(match self.settings.simultaneous_input_priority {
                SimultaneousInputPriority::Last => tr(language, Text::PriorityLast),
                SimultaneousInputPriority::First => tr(language, Text::PriorityFirst),
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.settings.simultaneous_input_priority,
                    SimultaneousInputPriority::Last,
                    tr(language, Text::PriorityLast),
                );
                ui.selectable_value(
                    &mut self.settings.simultaneous_input_priority,
                    SimultaneousInputPriority::First,
                    tr(language, Text::PriorityFirst),
                );
            });
    }

    fn right_rotation_setting(&mut self, ui: &mut Ui) {
        let language = self.settings.language;
        let label = |rotation| match rotation {
            RotationSystem::Srs => tr(language, Text::Srs),
            RotationSystem::SrsPlusTetrio => tr(language, Text::SrsPlusTetrio),
            RotationSystem::AllSpinTetrio => tr(language, Text::AllSpinTetrio),
            RotationSystem::Simple => tr(language, Text::SimpleRotation),
            RotationSystem::None => tr(language, Text::NoRotation),
        };
        egui::ComboBox::from_label(tr(language, Text::RotationSystem))
            .selected_text(label(self.settings.rotation_system))
            .show_ui(ui, |ui| {
                for rotation in [
                    RotationSystem::Srs,
                    RotationSystem::SrsPlusTetrio,
                    RotationSystem::AllSpinTetrio,
                    RotationSystem::Simple,
                    RotationSystem::None,
                ] {
                    ui.selectable_value(
                        &mut self.settings.rotation_system,
                        rotation,
                        label(rotation),
                    );
                }
            });
    }
}
