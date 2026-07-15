use std::fs::File;

use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, DynamicImage, Frame, ImageFormat, Rgba, RgbaImage};

use super::*;

const EXPORT_CELL: u32 = 28;

impl TetriLab {
    pub(crate) fn export_board_jpeg(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("JPEG image", &["jpg", "jpeg"])
            .set_file_name("tetrilab-board.jpg")
            .save_file()
        else {
            return;
        };
        let image = self.render_snapshot_image(&self.snapshot(), EXPORT_CELL);
        match DynamicImage::ImageRgba8(image)
            .to_rgb8()
            .save_with_format(&path, ImageFormat::Jpeg)
        {
            Ok(()) => self.status = format!("JPEG saved: {}", path.display()),
            Err(error) => self.status = format!("JPEG export failed: {error}"),
        }
    }

    pub(crate) fn export_history_gif(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Animated GIF", &["gif"])
            .set_file_name("tetrilab-history.gif")
            .save_file()
        else {
            return;
        };
        match self.write_history_gif(&path) {
            Ok(frame_count) => {
                self.status = format!("GIF saved: {} ({frame_count} frames)", path.display())
            }
            Err(error) => self.status = format!("GIF export failed: {error}"),
        }
    }

    pub(crate) fn copy_board_fumen(&mut self, ctx: &egui::Context) {
        match self.board_fumen() {
            Ok(fumen) => {
                self.state_text = fumen.clone();
                ctx.copy_text(fumen);
                self.status = "Fumen copied".to_owned();
            }
            Err(error) => self.status = format!("Fumen export failed: {error}"),
        }
    }

    pub(crate) fn save_board_fumen(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Fumen text", &["fumen", "txt"])
            .set_file_name("tetrilab-board.fumen")
            .save_file()
        else {
            return;
        };
        match self
            .board_fumen()
            .and_then(|fumen| fs::write(&path, fumen).map_err(|error| error.to_string()))
        {
            Ok(()) => self.status = format!("Fumen saved: {}", path.display()),
            Err(error) => self.status = format!("Fumen export failed: {error}"),
        }
    }

    fn write_history_gif(&self, path: &Path) -> Result<usize, String> {
        let current = self.snapshot();
        let snapshots = self
            .history
            .iter()
            .chain(std::iter::once(&current))
            .filter(|snapshot| snapshot.width == self.width && snapshot.height == self.height)
            .collect::<Vec<_>>();
        let file = File::create(path).map_err(|error| error.to_string())?;
        let mut encoder = GifEncoder::new_with_speed(file, 10);
        encoder
            .set_repeat(Repeat::Infinite)
            .map_err(|error| error.to_string())?;
        for (index, snapshot) in snapshots.iter().enumerate() {
            let delay_ms = if index + 1 == snapshots.len() {
                700
            } else {
                100
            };
            let image = self.render_snapshot_image(snapshot, EXPORT_CELL);
            encoder
                .encode_frame(Frame::from_parts(
                    image,
                    0,
                    0,
                    Delay::from_numer_denom_ms(delay_ms, 1),
                ))
                .map_err(|error| error.to_string())?;
        }
        Ok(snapshots.len())
    }

    fn board_fumen(&self) -> Result<String, String> {
        if self.width != 10 || self.height > 23 {
            return Err("Fumen export requires a 10-wide field with at most 23 rows.".to_owned());
        }
        let mut cells = self.board.clone();
        if let Some(active) = &self.active {
            for (x, y) in Self::active_cells(active) {
                if x >= 0 && y >= 0 && x < self.width as i32 && y < self.height as i32 {
                    cells[y as usize * self.width + x as usize] = Cell::Piece(active.piece);
                }
            }
        }
        let rows = cells
            .chunks(self.width)
            .map(|row| row.iter().copied().map(fumen_cell).collect::<String>())
            .collect::<Vec<_>>();
        crate::fumen::encode_colored_page(&rows)
    }

    fn render_snapshot_image(&self, snapshot: &Snapshot, cell_size: u32) -> RgbaImage {
        let width = snapshot.width as u32 * cell_size;
        let height = snapshot.height as u32 * cell_size;
        let mut image = RgbaImage::from_pixel(width, height, Rgba([18, 20, 24, 255]));
        for y in 0..snapshot.height {
            for x in 0..snapshot.width {
                paint_grid_cell(&mut image, x as u32, y as u32, cell_size);
                let cell = snapshot.board[y * snapshot.width + x];
                if cell != Cell::Empty {
                    paint_block(
                        &mut image,
                        x as u32,
                        y as u32,
                        cell_size,
                        self.cell_color(cell),
                    );
                }
            }
        }
        if let Some(active) = &snapshot.active {
            for (x, y) in Self::active_cells(active) {
                if x >= 0 && y >= 0 && x < snapshot.width as i32 && y < snapshot.height as i32 {
                    paint_block(
                        &mut image,
                        x as u32,
                        y as u32,
                        cell_size,
                        self.cell_color(Cell::Piece(active.piece)),
                    );
                }
            }
        }
        image
    }
}

fn fumen_cell(cell: Cell) -> char {
    match cell {
        Cell::Empty => '_',
        Cell::Piece(piece) => piece.as_char(),
        Cell::Garbage | Cell::Highlight => 'X',
    }
}

fn paint_grid_cell(image: &mut RgbaImage, x: u32, y: u32, size: u32) {
    let color = Rgba([42, 45, 52, 255]);
    for offset in 0..size {
        image.put_pixel(x * size + offset, y * size, color);
        image.put_pixel(x * size, y * size + offset, color);
    }
}

fn paint_block(image: &mut RgbaImage, x: u32, y: u32, size: u32, color: egui::Color32) {
    let fill = Rgba([color.r(), color.g(), color.b(), 255]);
    let shine = Rgba([
        color.r().saturating_add(45),
        color.g().saturating_add(45),
        color.b().saturating_add(45),
        255,
    ]);
    for py in 2..size.saturating_sub(2) {
        for px in 2..size.saturating_sub(2) {
            image.put_pixel(x * size + px, y * size + py, fill);
        }
    }
    for offset in 3..size.saturating_sub(3) {
        image.put_pixel(x * size + offset, y * size + 3, shine);
        image.put_pixel(x * size + 3, y * size + offset, shine);
    }
}
