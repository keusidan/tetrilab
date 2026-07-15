use eframe::egui::{self, Color32, Key, TextFormat, TextStyle, Ui, text::LayoutJob};

use crate::app::TetriLab;
use crate::i18n::{Text, tr};
use crate::model::{BagMode, Cell, PIECES};

impl TetriLab {
    pub(super) fn queue_bag_panel(&mut self, ui: &mut Ui) {
        let language = self.settings.language;
        ui.heading(tr(language, Text::QueueBag));

        ui.horizontal(|ui| {
            ui.label(if self.active.is_some() {
                tr(language, Text::CurrentQueue)
            } else {
                tr(language, Text::Queue)
            });
            let colors = PIECES.map(|piece| queue_text_color(self.cell_color(Cell::Piece(piece))));
            let mut layouter = move |ui: &Ui, text: &str, wrap_width: f32| {
                let mut job = colored_queue_layout(text, colors, ui);
                job.wrap.max_width = wrap_width;
                ui.fonts(|fonts| fonts.layout_job(job))
            };
            let editor_width = (ui.available_width() - 48.0).max(70.0);
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.queue_text)
                    .desired_width(editor_width)
                    .layouter(&mut layouter),
            );
            if response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
                self.apply_queue_text();
            }
            if ui.button(tr(language, Text::Set)).clicked() {
                self.apply_queue_text();
            }
        });

        ui.horizontal(|ui| {
            ui.label(tr(language, Text::Hold));
            ui.text_edit_singleline(&mut self.hold_text);
            if ui.button(tr(language, Text::Set)).clicked() {
                self.apply_hold_text();
            }
            if ui.button(tr(language, Text::Delete)).clicked() {
                self.push_history();
                self.hold = None;
                self.hold_text.clear();
            }
        });

        let selected_bag = match self.bag_mode {
            BagMode::SevenBag => tr(language, Text::SevenBag),
            BagMode::FourteenBag => tr(language, Text::FourteenBag),
            BagMode::Random => tr(language, Text::Random),
            BagMode::FixedList => tr(language, Text::FixedList),
        };
        egui::ComboBox::from_id_source("bag_mode")
            .selected_text(selected_bag)
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.bag_mode,
                    BagMode::SevenBag,
                    tr(language, Text::SevenBag),
                );
                ui.selectable_value(
                    &mut self.bag_mode,
                    BagMode::FourteenBag,
                    tr(language, Text::FourteenBag),
                );
                ui.selectable_value(
                    &mut self.bag_mode,
                    BagMode::Random,
                    tr(language, Text::Random),
                );
                ui.selectable_value(
                    &mut self.bag_mode,
                    BagMode::FixedList,
                    tr(language, Text::FixedList),
                );
            });
        if self.bag_mode == BagMode::FixedList {
            ui.text_edit_singleline(&mut self.fixed_list);
        }

        ui.horizontal(|ui| {
            if ui.button(tr(language, Text::Refill)).clicked() {
                self.push_history();
                self.refill_queue();
            }
            if ui.button(tr(language, Text::Shuffle)).clicked() {
                self.shuffle_queue();
            }
            if ui.button(tr(language, Text::NewSeed)).clicked() {
                self.reseed();
            }
        });
        ui.horizontal(|ui| {
            ui.monospace(format!("{} {}", tr(language, Text::Seed), self.seed));
            if ui.button(tr(language, Text::Copy)).clicked() {
                ui.ctx().copy_text(self.seed.to_string());
                self.status = tr(language, Text::SeedCopied).to_owned();
            }
        });
    }
}

fn queue_text_color(color: Color32) -> Color32 {
    const COLOR_WEIGHT: u16 = 2;
    const WHITE_WEIGHT: u16 = 3;
    const TOTAL_WEIGHT: u16 = COLOR_WEIGHT + WHITE_WEIGHT;
    let blend =
        |channel: u8| ((channel as u16 * COLOR_WEIGHT + 255 * WHITE_WEIGHT) / TOTAL_WEIGHT) as u8;
    Color32::from_rgb(blend(color.r()), blend(color.g()), blend(color.b()))
}

fn colored_queue_layout(text: &str, colors: [Color32; 7], ui: &Ui) -> LayoutJob {
    let mut job = LayoutJob::default();
    let font_id = TextStyle::Monospace.resolve(ui.style());
    for character in text.chars() {
        let color = PIECES
            .iter()
            .position(|piece| piece.as_char() == character.to_ascii_uppercase())
            .map(|index| colors[index])
            .unwrap_or_else(|| ui.visuals().text_color());
        job.append(
            &character.to_string(),
            0.0,
            TextFormat {
                font_id: font_id.clone(),
                color,
                ..Default::default()
            },
        );
    }
    job
}
