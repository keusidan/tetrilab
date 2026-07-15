use std::ops::RangeInclusive;

use eframe::egui::{self, Ui};

pub(super) fn format_time(seconds: f32) -> String {
    let minutes = (seconds / 60.0).floor() as u32;
    let seconds = seconds - minutes as f32 * 60.0;
    format!("{minutes}:{seconds:06.3}")
}

pub(super) fn handling_slider(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    range: RangeInclusive<f32>,
    show_ms: bool,
) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(
            egui::Slider::new(value, range)
                .step_by(0.5)
                .show_value(false),
        );
        let ms = (*value * 1000.0 / 60.0).round() as u64;
        if show_ms {
            ui.monospace(format!("{ms}MS  {:.1}F", *value));
        } else {
            ui.monospace(format!("{:.1}F", *value));
        }
    });
}
