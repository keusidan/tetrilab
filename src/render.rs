use eframe::egui::{Color32, Painter, Rect, Stroke};

use crate::model::{Cell, Piece};

pub(crate) fn draw_mino(painter: &Painter, rect: Rect, color: Color32, highlight: bool) {
    if highlight {
        painter.rect_filled(rect, 1.0, Color32::from_white_alpha(42));
        painter.rect_stroke(rect, 1.0, Stroke::new(2.0_f32, Color32::WHITE));
        return;
    }
    painter.rect_filled(rect, 2.0, color);
    painter.rect_stroke(
        rect,
        2.0,
        Stroke::new(1.0_f32, Color32::from_black_alpha(90)),
    );
    painter.rect_stroke(
        rect.shrink(3.0),
        1.0,
        Stroke::new(1.0_f32, Color32::from_white_alpha(75)),
    );
}

pub(crate) fn classify_shape(cells: &[(i32, i32)]) -> Option<Piece> {
    if cells.len() != 4 {
        return None;
    }
    let norm = normalize_cells(cells);
    let pieces = [
        (Piece::I, [(0, 1), (1, 1), (2, 1), (3, 1)]),
        (Piece::J, [(0, 0), (0, 1), (1, 1), (2, 1)]),
        (Piece::L, [(2, 0), (0, 1), (1, 1), (2, 1)]),
        (Piece::O, [(1, 0), (2, 0), (1, 1), (2, 1)]),
        (Piece::S, [(1, 0), (2, 0), (0, 1), (1, 1)]),
        (Piece::T, [(1, 0), (0, 1), (1, 1), (2, 1)]),
        (Piece::Z, [(0, 0), (1, 0), (1, 1), (2, 1)]),
    ];

    for (piece, shape) in pieces {
        let rotations = if piece == Piece::O { 1 } else { 4 };
        for rot in 0..rotations {
            let rotated = shape.map(|(x, y)| rotate_shape_cell(x, y, rot));
            if normalize_cells(&rotated) == norm {
                return Some(piece);
            }
        }
    }
    None
}

fn normalize_cells(cells: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let min_x = cells.iter().map(|c| c.0).min().unwrap_or(0);
    let min_y = cells.iter().map(|c| c.1).min().unwrap_or(0);
    let mut norm: Vec<_> = cells.iter().map(|(x, y)| (x - min_x, y - min_y)).collect();
    norm.sort_unstable();
    norm
}

fn rotate_shape_cell(x: i32, y: i32, rot: usize) -> (i32, i32) {
    match rot {
        0 => (x, y),
        1 => (2 - y, x),
        2 => (2 - x, 2 - y),
        _ => (y, 2 - x),
    }
}

pub(crate) fn color_to_cell(rgba: [u8; 4]) -> Cell {
    let [r, g, b, a] = rgba;
    if a < 32 || (r < 35 && g < 35 && b < 35) {
        return Cell::Empty;
    }
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    if max - min < 28 {
        return Cell::Garbage;
    }
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let hue = rgb_to_hue(rf, gf, bf);
    match hue as u16 {
        0..=18 | 344..=360 => Cell::Piece(Piece::Z),
        19..=45 => Cell::Piece(Piece::L),
        46..=75 => Cell::Piece(Piece::O),
        76..=150 => Cell::Piece(Piece::S),
        151..=205 => Cell::Piece(Piece::I),
        206..=250 => Cell::Piece(Piece::J),
        251..=320 => Cell::Piece(Piece::T),
        _ => Cell::Garbage,
    }
}
pub(crate) fn image_to_board_cells(
    pixels: &[[u8; 4]],
    image_width: usize,
    image_height: usize,
    board_width: usize,
    board_height: usize,
) -> Vec<Cell> {
    let bounds = detect_board_bounds(pixels, image_width, image_height).unwrap_or((
        0,
        0,
        image_width.saturating_sub(1),
        image_height.saturating_sub(1),
    ));
    let (left, top, right, bottom) = bounds;
    let usable_w = (right.saturating_sub(left) + 1).max(board_width) as f32;
    let usable_h = (bottom.saturating_sub(top) + 1).max(board_height) as f32;
    let cell_w = usable_w / board_width as f32;
    let cell_h = usable_h / board_height as f32;
    let mut cells = vec![Cell::Empty; board_width * board_height];

    for y in 0..board_height {
        for x in 0..board_width {
            let mut samples = Vec::new();
            for (ox, oy) in [
                (0.50_f32, 0.50_f32),
                (0.35, 0.35),
                (0.65, 0.35),
                (0.35, 0.65),
                (0.65, 0.65),
            ] {
                let px = (left as f32 + (x as f32 + ox) * cell_w)
                    .round()
                    .clamp(0.0, (image_width - 1) as f32) as usize;
                let py = (top as f32 + (y as f32 + oy) * cell_h)
                    .round()
                    .clamp(0.0, (image_height - 1) as f32) as usize;
                samples.push(pixels[py * image_width + px]);
            }
            cells[y * board_width + x] = dominant_cell(samples);
        }
    }

    cells
}

fn detect_board_bounds(
    pixels: &[[u8; 4]],
    image_width: usize,
    image_height: usize,
) -> Option<(usize, usize, usize, usize)> {
    let mut min_x = image_width;
    let mut min_y = image_height;
    let mut max_x = 0;
    let mut max_y = 0;
    let mut found = false;

    for y in 0..image_height {
        for x in 0..image_width {
            let [r, g, b, a] = pixels[y * image_width + x];
            if a < 32 {
                continue;
            }
            let bright = r.max(g).max(b);
            let contrast = bright.saturating_sub(r.min(g).min(b));
            let is_grid = bright >= 22 && bright <= 90 && contrast <= 30;
            let is_block = bright >= 120;
            if is_grid || is_block {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
                found = true;
            }
        }
    }

    found.then_some((min_x, min_y, max_x, max_y))
}

fn dominant_cell(samples: Vec<[u8; 4]>) -> Cell {
    let mut best = Cell::Empty;
    let mut best_score = 0_u16;
    for rgba in samples {
        let cell = color_to_cell(rgba);
        let [r, g, b, a] = rgba;
        let score = if a < 32 {
            0
        } else {
            r.max(g).max(b) as u16 + r.max(g).max(b).saturating_sub(r.min(g).min(b)) as u16
        };
        if cell != Cell::Empty && score > best_score {
            best = cell;
            best_score = score;
        }
    }
    best
}

fn rgb_to_hue(r: f32, g: f32, b: f32) -> f32 {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    if delta == 0.0 {
        return 0.0;
    }
    let hue = if max == r {
        60.0 * (((g - b) / delta) % 6.0)
    } else if max == g {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    if hue < 0.0 { hue + 360.0 } else { hue }
}
