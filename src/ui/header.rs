use eframe::egui::{self, Color32, Rect, Response, Sense, Stroke, Ui, pos2, vec2};

use crate::app::TetriLab;
use crate::i18n::{Text, tr};
use crate::model::Language;

impl TetriLab {
    pub(super) fn top_header(&mut self, ui: &mut Ui) {
        let language = self.settings.language;
        ui.horizontal(|ui| {
            if ui
                .small_button(if self.settings.left_panel_open {
                    "<<"
                } else {
                    ">>"
                })
                .on_hover_text(tr(language, Text::ToggleLeftPanel))
                .clicked()
            {
                self.settings.left_panel_open = !self.settings.left_panel_open;
                self.save_settings();
            }
            ui.heading("TetriLab");
            ui.separator();
            ui.label(format!(
                "{} {}  {} {}  {} {}  APP {:.2}",
                tr(language, Text::Lines),
                self.stats.lines,
                tr(language, Text::Attack),
                self.stats.attack,
                tr(language, Text::Pieces),
                self.stats.pieces,
                if self.stats.pieces == 0 {
                    0.0
                } else {
                    self.stats.attack as f32 / self.stats.pieces as f32
                }
            ));
            if self.stats.perfect_clear {
                ui.colored_label(
                    Color32::from_rgb(255, 239, 89),
                    tr(language, Text::PerfectClear),
                );
            }
            if self.stats.top_out {
                ui.colored_label(Color32::from_rgb(255, 67, 79), tr(language, Text::TopOut));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button(if self.settings.right_panel_open {
                        ">>"
                    } else {
                        "<<"
                    })
                    .on_hover_text(tr(language, Text::ToggleRightPanel))
                    .clicked()
                {
                    self.settings.right_panel_open = !self.settings.right_panel_open;
                    self.save_settings();
                }
                if flag_button(
                    ui,
                    Language::Japanese,
                    self.settings.language == Language::Japanese,
                )
                .on_hover_text(tr(Language::Japanese, Text::Japanese))
                .clicked()
                {
                    self.settings.language = Language::Japanese;
                    self.save_settings();
                }
                if flag_button(
                    ui,
                    Language::English,
                    self.settings.language == Language::English,
                )
                .on_hover_text(tr(Language::English, Text::English))
                .clicked()
                {
                    self.settings.language = Language::English;
                    self.save_settings();
                }
                ui.separator();
                ui.label(&self.status);
            });
        });
    }
}

fn flag_button(ui: &mut Ui, language: Language, selected: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(30.0, 20.0), Sense::click());
    let painter = ui.painter_at(rect);
    let flag = rect.shrink(2.0);
    painter.rect_filled(flag, 0.0, Color32::WHITE);
    match language {
        Language::Japanese => {
            painter.circle_filled(flag.center(), 5.0, Color32::from_rgb(188, 0, 45));
        }
        Language::English => {
            let stripe_height = flag.height() / 7.0;
            for stripe in (0..7).step_by(2) {
                let stripe_rect = Rect::from_min_max(
                    pos2(flag.left(), flag.top() + stripe as f32 * stripe_height),
                    pos2(
                        flag.right(),
                        flag.top() + (stripe + 1) as f32 * stripe_height,
                    ),
                );
                painter.rect_filled(stripe_rect, 0.0, Color32::from_rgb(178, 34, 52));
            }
            painter.rect_filled(
                Rect::from_min_size(flag.min, vec2(flag.width() * 0.45, flag.height() * 0.55)),
                0.0,
                Color32::from_rgb(60, 59, 110),
            );
        }
    }
    painter.rect_stroke(
        flag,
        0.0,
        Stroke::new(
            if selected { 2.0_f32 } else { 1.0_f32 },
            if selected {
                Color32::from_rgb(255, 214, 78)
            } else {
                Color32::from_gray(110)
            },
        ),
    );
    response
}
