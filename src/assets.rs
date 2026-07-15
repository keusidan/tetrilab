use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, Painter, Rect};
use serde::{Deserialize, Serialize};

use crate::model::Cell;

mod archive;
mod audio;
mod skin;

use archive::read_zip;
use audio::AudioPlayer;
use skin::CustomSkin;

#[derive(Clone)]
pub(crate) struct PackInfo {
    pub(crate) id: String,
    pub(crate) name: String,
}

pub(crate) struct ImportResult {
    pub(crate) skin_id: Option<String>,
    pub(crate) sfx_id: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct PackManifest {
    id: String,
    name: String,
    minos: Option<String>,
    ghost: Option<String>,
    #[serde(default)]
    skin_format: Option<String>,
}

pub(crate) struct AssetManager {
    data_dir: PathBuf,
    pub(crate) skins: Vec<PackInfo>,
    pub(crate) sfx_packs: Vec<PackInfo>,
    skin: Option<CustomSkin>,
    sfx_dir: Option<PathBuf>,
    audio: Option<AudioPlayer>,
}

impl AssetManager {
    pub(crate) fn new(ctx: &egui::Context, skin_id: &str, sfx_id: &str) -> Self {
        let data_dir = asset_data_dir();
        let _ = fs::create_dir_all(data_dir.join("skins"));
        let _ = fs::create_dir_all(data_dir.join("sfx"));
        let mut manager = Self {
            data_dir,
            skins: Vec::new(),
            sfx_packs: Vec::new(),
            skin: None,
            sfx_dir: None,
            audio: AudioPlayer::new(),
        };
        manager.refresh();
        let _ = manager.select_skin(ctx, skin_id);
        manager.select_sfx(sfx_id);
        manager
    }

    pub(crate) fn refresh(&mut self) {
        self.skins = scan_packs(&self.data_dir.join("skins"), true);
        self.sfx_packs = scan_packs(&self.data_dir.join("sfx"), false);
    }

    pub(crate) fn select_skin(&mut self, ctx: &egui::Context, id: &str) -> Result<(), String> {
        self.skin = None;
        if id == "default" {
            return Ok(());
        }
        let dir = self.data_dir.join("skins").join(id);
        let manifest = read_manifest(&dir)?;
        let minos_name = manifest
            .minos
            .ok_or_else(|| "Skin manifest has no minos image.".to_owned())?;
        let minos = fs::read(dir.join(minos_name)).map_err(|error| error.to_string())?;
        let ghost = manifest
            .ghost
            .map(|name| fs::read(dir.join(name)).map_err(|error| error.to_string()))
            .transpose()?;
        self.skin = Some(CustomSkin::load(
            ctx,
            id,
            &minos,
            ghost.as_deref(),
            manifest.skin_format.as_deref(),
        )?);
        Ok(())
    }

    pub(crate) fn select_sfx(&mut self, id: &str) {
        self.sfx_dir = (id != "default")
            .then(|| self.data_dir.join("sfx").join(id))
            .filter(|dir| dir.is_dir());
    }

    pub(crate) fn import_zip(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
    ) -> Result<ImportResult, String> {
        let entries = read_zip(path)?;
        let display_name = path
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("TETR.IO PLUS pack")
            .to_owned();
        let base_id = slug(&display_name);
        let minos = entries
            .iter()
            .filter(|entry| {
                let name = entry.name.to_ascii_lowercase();
                is_pack_file(&name) && name.ends_with(".png") && !name.contains("ghost")
            })
            .min_by_key(|entry| {
                let name = entry.name.to_ascii_lowercase();
                (!name.contains("mino"), !name.contains("connected"))
            });
        let ghost = entries.iter().find(|entry| {
            let name = entry.name.to_ascii_lowercase();
            is_pack_file(&name) && name.ends_with(".png") && name.contains("ghost")
        });
        let sounds = entries
            .iter()
            .filter(|entry| {
                let name = entry.name.to_ascii_lowercase();
                is_pack_file(&name) && name.ends_with(".wav")
            })
            .collect::<Vec<_>>();
        if minos.is_none() && sounds.is_empty() {
            return Err("ZIP contains no supported minos PNG or WAV sound effects.".to_owned());
        }

        let skin_id = if let Some(minos) = minos {
            let id = unique_id(&self.data_dir.join("skins"), &base_id);
            let skin_format = skin_format_key(&minos.name);
            let loaded_skin = CustomSkin::load(
                ctx,
                &id,
                &minos.data,
                ghost.map(|entry| entry.data.as_slice()),
                skin_format.as_deref(),
            )?;
            let dir = self.data_dir.join("skins").join(&id);
            fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
            let minos_name = "minos.png";
            fs::write(dir.join(minos_name), &minos.data).map_err(|error| error.to_string())?;
            let ghost_name = if let Some(ghost) = ghost {
                fs::write(dir.join("ghost.png"), &ghost.data).map_err(|error| error.to_string())?;
                Some("ghost.png".to_owned())
            } else {
                None
            };
            let manifest = PackManifest {
                id: id.clone(),
                name: display_name.clone(),
                minos: Some(minos_name.to_owned()),
                ghost: ghost_name,
                skin_format,
            };
            write_manifest(&dir, &manifest)?;
            self.skin = Some(loaded_skin);
            Some(id)
        } else {
            None
        };

        let sfx_id = if sounds.is_empty() {
            None
        } else {
            let id = unique_id(&self.data_dir.join("sfx"), &base_id);
            let dir = self.data_dir.join("sfx").join(&id);
            fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
            for sound in sounds {
                let Some(name) = Path::new(&sound.name).file_name() else {
                    continue;
                };
                fs::write(
                    dir.join(name.to_string_lossy().to_ascii_lowercase()),
                    &sound.data,
                )
                .map_err(|error| error.to_string())?;
            }
            write_manifest(
                &dir,
                &PackManifest {
                    id: id.clone(),
                    name: display_name,
                    minos: None,
                    ghost: None,
                    skin_format: None,
                },
            )?;
            self.sfx_dir = Some(dir);
            Some(id)
        };
        self.refresh();
        Ok(ImportResult { skin_id, sfx_id })
    }

    pub(crate) fn paint_skin(
        &self,
        painter: &Painter,
        rect: Rect,
        cell: Cell,
        ghost: bool,
    ) -> bool {
        self.skin
            .as_ref()
            .is_some_and(|skin| skin.paint(painter, rect, cell, ghost))
    }

    pub(crate) fn skin_color(&self, cell: Cell) -> Option<Color32> {
        self.skin.as_ref().and_then(|skin| skin.color(cell))
    }

    pub(crate) fn play_sfx(&self, event: &str, volume: f32) {
        if let (Some(audio), Some(dir)) = (&self.audio, &self.sfx_dir) {
            audio.play(dir, event, volume);
        }
    }
}

fn is_pack_file(name: &str) -> bool {
    !name.starts_with("__macosx/")
        && !name
            .rsplit('/')
            .next()
            .is_some_and(|file| file.starts_with("._"))
}

fn skin_format_key(name: &str) -> Option<String> {
    let name = name.to_ascii_lowercase();
    if name.contains("unconnected") {
        Some("unconnected".to_owned())
    } else if name.contains("connected") {
        Some("connected".to_owned())
    } else {
        None
    }
}

fn asset_data_dir() -> PathBuf {
    if let Ok(path) = env::var("TETRILAB_DATA_DIR") {
        return PathBuf::from(path).join("assets");
    }
    #[cfg(target_os = "windows")]
    if let Ok(path) = env::var("APPDATA") {
        return PathBuf::from(path).join("TetriLab").join("assets");
    }
    #[cfg(target_os = "macos")]
    if let Ok(home) = env::var("HOME") {
        return PathBuf::from(home).join("Library/Application Support/TetriLab/assets");
    }
    if let Ok(path) = env::var("XDG_DATA_HOME") {
        return PathBuf::from(path).join("tetrilab/assets");
    }
    PathBuf::from(env::var("HOME").unwrap_or_else(|_| ".".to_owned()))
        .join(".local/share/tetrilab/assets")
}

fn scan_packs(root: &Path, require_skin: bool) -> Vec<PackInfo> {
    let mut packs = fs::read_dir(root)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| read_manifest(&entry.path()).ok())
        .filter(|manifest| !require_skin || manifest.minos.is_some())
        .map(|manifest| PackInfo {
            id: manifest.id,
            name: manifest.name,
        })
        .collect::<Vec<_>>();
    packs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    packs
}

fn read_manifest(dir: &Path) -> Result<PackManifest, String> {
    let data = fs::read(dir.join("manifest.json")).map_err(|error| error.to_string())?;
    serde_json::from_slice(&data).map_err(|error| error.to_string())
}

fn write_manifest(dir: &Path, manifest: &PackManifest) -> Result<(), String> {
    let data = serde_json::to_vec_pretty(manifest).map_err(|error| error.to_string())?;
    fs::write(dir.join("manifest.json"), data).map_err(|error| error.to_string())
}

fn slug(name: &str) -> String {
    let value = name
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if value.is_empty() {
        "pack".to_owned()
    } else {
        value
    }
}

fn unique_id(root: &Path, base: &str) -> String {
    if !root.join(base).exists() {
        return base.to_owned();
    }
    (2..)
        .map(|suffix| format!("{base}-{suffix}"))
        .find(|id| !root.join(id).exists())
        .unwrap()
}
