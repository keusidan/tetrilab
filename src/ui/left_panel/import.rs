use eframe::egui::{Key, Ui};

use crate::app::TetriLab;
use crate::i18n::{Text, tr};

impl TetriLab {
    pub(super) fn import_panel(&mut self, ui: &mut Ui) {
        let language = self.settings.language;
        ui.heading(tr(language, Text::Import));
        if ui.button(tr(language, Text::OpenImage)).clicked()
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("Images", &["png", "bmp", "jpg", "jpeg"])
                .pick_file()
        {
            self.import_image_path(path);
        }
        if ui.button(tr(language, Text::ClipboardImage)).clicked() {
            self.import_clipboard_image();
        }

        ui.label(tr(language, Text::Fumen));
        ui.horizontal(|ui| {
            let response = ui.text_edit_singleline(&mut self.fumen_text);
            if response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
                self.import_fumen_text();
            }
            if ui.button(tr(language, Text::ImportFumen)).clicked() {
                self.import_fumen_text();
            }
        });
        if ui.button(tr(language, Text::ClipboardFumen)).clicked() {
            self.import_fumen_from_clipboard();
        }
    }
}
