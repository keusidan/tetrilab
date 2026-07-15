use eframe::egui::{self, Color32, Painter, Rect, TextureHandle, TextureOptions, pos2};

use crate::model::{Cell, Piece};

pub(super) struct CustomSkin {
    minos: SkinTexture,
    ghost: Option<SkinTexture>,
    colors: [Color32; 8],
}

struct SkinTexture {
    handle: TextureHandle,
    format: SkinFormat,
}

#[derive(Clone, Copy)]
enum SkinFormat {
    Connected,
    Unconnected,
    LegacyStrip,
}

impl CustomSkin {
    pub(super) fn load(
        ctx: &egui::Context,
        id: &str,
        minos_bytes: &[u8],
        ghost_bytes: Option<&[u8]>,
        format_hint: Option<&str>,
    ) -> Result<Self, String> {
        let expected = SkinFormat::from_hint(format_hint)?;
        let (minos, colors) =
            SkinTexture::load(ctx, &format!("skin-{id}-minos"), minos_bytes, expected)?;
        let ghost = ghost_bytes
            .map(|bytes| {
                SkinTexture::load(ctx, &format!("skin-{id}-ghost"), bytes, Some(minos.format))
            })
            .transpose()?
            .map(|(texture, _)| texture);
        Ok(Self {
            minos,
            ghost,
            colors,
        })
    }

    pub(super) fn paint(&self, painter: &Painter, rect: Rect, cell: Cell, ghost: bool) -> bool {
        let Some(index) = cell_index(cell) else {
            return false;
        };
        let texture = if ghost {
            self.ghost.as_ref().unwrap_or(&self.minos)
        } else {
            &self.minos
        };
        let tint = if ghost && self.ghost.is_none() {
            Color32::from_white_alpha(80)
        } else {
            Color32::WHITE
        };
        painter.image(texture.handle.id(), rect, texture.uv(index), tint);
        true
    }

    pub(super) fn color(&self, cell: Cell) -> Option<Color32> {
        cell_index(cell).map(|index| self.colors[index])
    }
}

impl SkinTexture {
    fn load(
        ctx: &egui::Context,
        texture_name: &str,
        bytes: &[u8],
        expected_format: Option<SkinFormat>,
    ) -> Result<(Self, [Color32; 8]), String> {
        let image = image::load_from_memory(bytes)
            .map_err(|error| format!("Invalid skin image: {error}"))?
            .to_rgba8();
        let (width, height) = image.dimensions();
        let format = expected_format.unwrap_or(detect_minos_format(width, height)?);
        validate_format(format, width, height)?;
        let color_image = egui::ColorImage::from_rgba_unmultiplied(
            [width as usize, height as usize],
            image.as_raw(),
        );
        let handle = ctx.load_texture(texture_name, color_image, TextureOptions::NEAREST);
        let colors = std::array::from_fn(|index| {
            let uv = format.uv(index);
            let x = (((uv.min.x + uv.max.x) * 0.5) * width as f32)
                .floor()
                .clamp(0.0, width.saturating_sub(1) as f32) as u32;
            let y = (((uv.min.y + uv.max.y) * 0.5) * height as f32)
                .floor()
                .clamp(0.0, height.saturating_sub(1) as f32) as u32;
            let pixel = image.get_pixel(x, y).0;
            Color32::from_rgba_unmultiplied(pixel[0], pixel[1], pixel[2], pixel[3])
        });
        Ok((Self { handle, format }, colors))
    }

    fn uv(&self, index: usize) -> Rect {
        self.format.uv(index)
    }
}

impl SkinFormat {
    fn from_hint(hint: Option<&str>) -> Result<Option<Self>, String> {
        match hint {
            None => Ok(None),
            Some("connected") => Ok(Some(Self::Connected)),
            Some("unconnected") => Ok(Some(Self::Unconnected)),
            Some("legacy") => Ok(Some(Self::LegacyStrip)),
            Some(value) => Err(format!("Unknown skin format in manifest: {value}")),
        }
    }

    fn uv(self, index: usize) -> Rect {
        match self {
            Self::Connected => {
                // TETR.IO connected UHD atlas: each color owns a 192x288 area.
                // The bottom-right 96x96 sprite is the standalone-cell variant.
                let (base_x, base_y) = match index {
                    0 => (0.0, 288.0),   // I
                    1 => (192.0, 288.0), // J
                    2 => (192.0, 0.0),   // L
                    3 => (384.0, 0.0),   // O
                    4 => (576.0, 0.0),   // S
                    5 => (384.0, 288.0), // T
                    6 => (0.0, 0.0),     // Z
                    _ => (576.0, 288.0), // Garbage
                };
                normalized_rect(base_x + 96.0, base_y + 192.0, 96.0, 1024.0, 1024.0)
            }
            Self::Unconnected => {
                // TETR.IO HD atlas: 48x48 slots in Z, L, O, S, I / J, T order.
                let (x, y) = match index {
                    0 => (192.0, 0.0),  // I
                    1 => (0.0, 48.0),   // J
                    2 => (48.0, 0.0),   // L
                    3 => (96.0, 0.0),   // O
                    4 => (144.0, 0.0),  // S
                    5 => (48.0, 48.0),  // T
                    6 => (0.0, 0.0),    // Z
                    _ => (144.0, 48.0), // Garbage
                };
                normalized_rect(x, y, 48.0, 256.0, 256.0)
            }
            Self::LegacyStrip => {
                let source_index = match index {
                    0 => 4,
                    1 => 5,
                    2 => 1,
                    3 => 2,
                    4 => 3,
                    5 => 6,
                    6 => 0,
                    _ => 7,
                };
                normalized_rect(source_index as f32 * 31.0, 0.0, 30.0, 372.0, 30.0)
            }
        }
    }
}

fn detect_minos_format(width: u32, height: u32) -> Result<SkinFormat, String> {
    if width * 30 == height * 372 {
        Ok(SkinFormat::LegacyStrip)
    } else if width == height && width >= 768 {
        Ok(SkinFormat::Connected)
    } else if width == height && width >= 256 {
        Ok(SkinFormat::Unconnected)
    } else {
        Err(format!(
            "Unsupported TETR.IO PLUS skin dimensions: {width}x{height}"
        ))
    }
}

fn validate_format(format: SkinFormat, width: u32, height: u32) -> Result<(), String> {
    let valid = match format {
        SkinFormat::Connected | SkinFormat::Unconnected => width == height,
        SkinFormat::LegacyStrip => width * 30 == height * 372,
    };
    valid
        .then_some(())
        .ok_or_else(|| format!("Skin and ghost formats do not match: {width}x{height}"))
}

fn normalized_rect(x: f32, y: f32, size: f32, width: f32, height: f32) -> Rect {
    Rect::from_min_max(
        pos2(x / width, y / height),
        pos2((x + size) / width, (y + size) / height),
    )
}

fn cell_index(cell: Cell) -> Option<usize> {
    match cell {
        Cell::Piece(Piece::I) => Some(0),
        Cell::Piece(Piece::J) => Some(1),
        Cell::Piece(Piece::L) => Some(2),
        Cell::Piece(Piece::O) => Some(3),
        Cell::Piece(Piece::S) => Some(4),
        Cell::Piece(Piece::T) => Some(5),
        Cell::Piece(Piece::Z) => Some(6),
        Cell::Garbage => Some(7),
        Cell::Empty | Cell::Highlight => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_tetrio_plus_square_formats() {
        assert!(matches!(
            detect_minos_format(1024, 1024),
            Ok(SkinFormat::Connected)
        ));
        assert!(matches!(
            detect_minos_format(256, 256),
            Ok(SkinFormat::Unconnected)
        ));
        assert!(matches!(
            detect_minos_format(512, 512),
            Ok(SkinFormat::Unconnected)
        ));
    }
}
