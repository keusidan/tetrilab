use eframe::egui::{self, Ui};

use crate::app::TetriLab;
use crate::i18n::{Text, tr};

impl TetriLab {
    pub(super) fn right_asset_settings(&mut self, ui: &mut Ui) {
        let language = self.settings.language;
        let skins = self.assets.skins.clone();
        let selected_skin = skins
            .iter()
            .find(|pack| pack.id == self.settings.skin_id)
            .map(|pack| pack.name.as_str())
            .unwrap_or("Default");
        let skin_before = self.settings.skin_id.clone();
        egui::ComboBox::from_label(tr(language, Text::Skin))
            .selected_text(selected_skin)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.settings.skin_id, "default".to_owned(), "Default");
                for pack in &skins {
                    ui.selectable_value(&mut self.settings.skin_id, pack.id.clone(), &pack.name);
                }
            });
        if self.settings.skin_id != skin_before {
            match self.assets.select_skin(ui.ctx(), &self.settings.skin_id) {
                Ok(()) => self.save_settings(),
                Err(error) => {
                    self.settings.skin_id = "default".to_owned();
                    let _ = self.assets.select_skin(ui.ctx(), "default");
                    self.status = format!("Skin load failed: {error}");
                }
            }
        }

        let sfx_packs = self.assets.sfx_packs.clone();
        let selected_sfx = sfx_packs
            .iter()
            .find(|pack| pack.id == self.settings.sfx_id)
            .map(|pack| pack.name.as_str())
            .unwrap_or("Default");
        let sfx_before = self.settings.sfx_id.clone();
        egui::ComboBox::from_label(tr(language, Text::SfxPack))
            .selected_text(selected_sfx)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.settings.sfx_id, "default".to_owned(), "Default");
                for pack in &sfx_packs {
                    ui.selectable_value(&mut self.settings.sfx_id, pack.id.clone(), &pack.name);
                }
            });
        if self.settings.sfx_id != sfx_before {
            self.assets.select_sfx(&self.settings.sfx_id);
            self.assets.play_sfx("rotate", self.settings.volume);
            self.save_settings();
        }

        ui.horizontal_wrapped(|ui| {
            if ui.button(tr(language, Text::ImportAssetZip)).clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("TETR.IO PLUS ZIP", &["zip"])
                    .pick_file()
            {
                match self.assets.import_zip(ui.ctx(), &path) {
                    Ok(imported) => {
                        if let Some(id) = imported.skin_id {
                            self.settings.skin_id = id;
                        }
                        if let Some(id) = imported.sfx_id {
                            self.settings.sfx_id = id;
                        }
                        self.save_settings();
                        self.status = tr(language, Text::AssetImported).to_owned();
                    }
                    Err(error) => self.status = format!("Asset import failed: {error}"),
                }
            }
            if ui.button(tr(language, Text::TestSfx)).clicked() {
                self.assets.play_sfx("rotate", self.settings.volume);
            }
        });
    }
}
