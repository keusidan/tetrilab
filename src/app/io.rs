use super::*;

impl TetriLab {
    pub(crate) fn encode_state(&self) -> Result<String, String> {
        let json = serde_json::to_vec(&self.snapshot()).map_err(|e| e.to_string())?;
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&json).map_err(|e| e.to_string())?;
        let bytes = encoder.finish().map_err(|e| e.to_string())?;
        Ok(format!("TETRILAB1:{}", URL_SAFE_NO_PAD.encode(bytes)))
    }

    pub(crate) fn decode_state(&mut self, text: &str) -> Result<(), String> {
        let payload = text
            .trim()
            .strip_prefix("TETRILAB1:")
            .unwrap_or(text.trim());
        let bytes = URL_SAFE_NO_PAD.decode(payload).map_err(|e| e.to_string())?;
        let mut decoder = ZlibDecoder::new(bytes.as_slice());
        let mut json = Vec::new();
        decoder.read_to_end(&mut json).map_err(|e| e.to_string())?;
        let snap: Snapshot = serde_json::from_slice(&json).map_err(|e| e.to_string())?;
        self.push_history();
        self.restore(snap);
        if self.settings.auto_shuffle_on_paste {
            self.shuffle_queue();
        }
        Ok(())
    }

    pub(crate) fn copy_state_to_clipboard(&mut self) {
        match self.encode_state() {
            Ok(text) => {
                self.state_text = text.clone();
                if let Ok(mut clipboard) = Clipboard::new() {
                    let _ = clipboard.set_text(text);
                }
                self.status = "State copied".to_owned();
            }
            Err(err) => self.status = format!("Copy failed: {err}"),
        }
    }

    pub(crate) fn paste_state_from_clipboard(&mut self) {
        let text = Clipboard::new()
            .and_then(|mut c| c.get_text())
            .unwrap_or_else(|_| self.state_text.clone());
        match self.decode_state(&text) {
            Ok(()) => {
                self.state_text = text;
                self.status = "State pasted".to_owned();
            }
            Err(err) => self.status = format!("Paste failed: {err}"),
        }
    }

    pub(crate) fn import_image_path(&mut self, path: std::path::PathBuf) {
        match image::open(path) {
            Ok(img) => {
                self.push_history();
                let img = img.to_rgba8();
                let pixels = rgba_bytes_to_pixels(img.as_raw());
                self.board = image_to_board_cells(
                    &pixels,
                    img.width() as usize,
                    img.height() as usize,
                    self.width,
                    self.height,
                );
                self.status = "Image imported".to_owned();
            }
            Err(err) => self.status = format!("Image import failed: {err}"),
        }
    }

    pub(crate) fn import_clipboard_image(&mut self) {
        match Clipboard::new().and_then(|mut c| c.get_image()) {
            Ok(img) => {
                self.push_history();
                let pixels = rgba_bytes_to_pixels(&img.bytes);
                self.board =
                    image_to_board_cells(&pixels, img.width, img.height, self.width, self.height);
                self.status = "Clipboard image imported".to_owned();
            }
            Err(err) => self.status = format!("Clipboard image failed: {err}"),
        }
    }

    pub(crate) fn import_fumen_text(&mut self) {
        if self.solver_is_running() {
            return;
        }
        let source = self.fumen_text.clone();
        match crate::fumen::decode_first_page(&source) {
            Ok(rows) => {
                self.push_history();
                self.stop_play();
                self.width = 10;
                self.height = rows.len().clamp(4, BOARD_MAX);
                self.board = rows
                    .iter()
                    .flat_map(|row| row.chars())
                    .map(fumen_cell)
                    .collect();
                self.board.resize(self.width * self.height, Cell::Empty);
                self.solver_solution.clear();
                self.sync_text_fields();
                self.status = "Fumen first page imported".to_owned();
            }
            Err(error) => self.status = format!("Fumen import failed: {error}"),
        }
    }

    pub(crate) fn import_fumen_from_clipboard(&mut self) {
        match Clipboard::new().and_then(|mut clipboard| clipboard.get_text()) {
            Ok(text) => {
                self.fumen_text = text;
                self.import_fumen_text();
            }
            Err(error) => self.status = format!("Clipboard fumen failed: {error}"),
        }
    }
}

fn fumen_cell(value: char) -> Cell {
    Piece::from_char(value).map(Cell::Piece).unwrap_or_else(|| {
        if value == 'X' {
            Cell::Garbage
        } else {
            Cell::Empty
        }
    })
}

pub(super) fn load_settings() -> Settings {
    let path = Path::new(SETTINGS_PATH);
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
        .unwrap_or_default()
}

pub(super) fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let candidates = [
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Medium.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJKjp-Regular.otf",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansJP-Regular.ttf",
        "/usr/share/fonts/truetype/fonts-japanese-gothic.ttf",
        "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc",
        "/System/Library/Fonts/AppleSDGothicNeo.ttc",
        "C:/Windows/Fonts/YuGothR.ttc",
        "C:/Windows/Fonts/msgothic.ttc",
    ];

    if let Some((idx, bytes)) = candidates
        .iter()
        .enumerate()
        .find_map(|(idx, path)| fs::read(path).ok().map(|bytes| (idx, bytes)))
    {
        let name = format!("cjk_font_{idx}");
        fonts
            .font_data
            .insert(name.clone(), FontData::from_owned(bytes));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, name.clone());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, name);
        ctx.set_fonts(fonts);
    }
}

fn rgba_bytes_to_pixels(bytes: &[u8]) -> Vec<[u8; 4]> {
    bytes
        .chunks_exact(4)
        .map(|chunk| [chunk[0], chunk[1], chunk[2], chunk[3]])
        .collect()
}
