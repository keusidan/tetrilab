use std::fs;
use std::path::Path;

use super::*;

pub(super) struct PathResultExcerpt {
    pub(super) excerpt: String,
    pub(super) selected_operation: Option<String>,
    pub(super) result_files: Vec<String>,
    pub(super) patterns: Vec<String>,
}

pub(super) fn read_path_result_excerpt(
    output_base: &Path,
    current_piece: Option<Piece>,
    hold_piece: Option<Piece>,
    field_text: &str,
) -> Result<Option<PathResultExcerpt>, String> {
    let mut candidates = vec![
        result_path(output_base, "unique.csv"),
        result_path(output_base, "minimal.csv"),
    ];
    candidates.push(output_base.to_path_buf());

    let result_files = candidates
        .iter()
        .filter(|path| path.is_file())
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();

    for path in candidates {
        if !path.is_file() {
            continue;
        }
        let text = fs::read_to_string(&path)
            .map_err(|err| format!("Failed to read solution-finder result file: {err}"))?;
        let patterns = text
            .lines()
            .map(str::trim)
            .filter(|line| is_path_solution_line(line))
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let selected_operation = text
            .lines()
            .find_map(|line| pre_clear_operation(line, current_piece, None, field_text))
            .or_else(|| {
                text.lines()
                    .find_map(|line| pre_clear_operation(line, None, hold_piece, field_text))
            })
            .map(str::to_owned);
        let mut lines = text.lines();
        let excerpt = lines.by_ref().take(80).collect::<Vec<_>>().join("\n");
        let omitted = lines.count();
        let mut output = format!("file: {}\n{excerpt}", path.display());
        if omitted > 0 {
            output.push_str(&format!("\n... {omitted} more solution lines omitted"));
        }
        if !result_files.is_empty() {
            output.push_str("\n\nall result files\n");
            output.push_str(&result_files.join("\n"));
        }
        return Ok(Some(PathResultExcerpt {
            excerpt: output,
            selected_operation,
            result_files,
            patterns,
        }));
    }
    Ok(None)
}

fn result_path(output_base: &Path, suffix: &str) -> std::path::PathBuf {
    let name = output_base
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("result");
    output_base.with_file_name(format!("{name}_{suffix}"))
}

pub(super) fn is_path_solution_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.len() >= 7
        && trimmed
            .chars()
            .next()
            .is_some_and(|ch| matches!(ch, 'T' | 'I' | 'J' | 'L' | 'S' | 'Z' | 'O'))
        && trimmed.contains(',')
}

pub(super) fn parse_operation_cells(
    operation: &str,
    board_height: usize,
) -> Vec<(usize, usize, Piece)> {
    let Some((piece, rotation, axis_x, axis_y)) = parse_operation(operation) else {
        return Vec::new();
    };
    sfinder_blocks(piece, rotation)
        .into_iter()
        .filter_map(|(dx, dy)| {
            let x = axis_x + dx;
            let y = board_height as i32 - 1 - (axis_y + dy);
            ((0..10).contains(&x) && (0..board_height as i32).contains(&y))
                .then_some((x as usize, y as usize, piece))
        })
        .collect()
}

fn pre_clear_operation<'a>(
    line: &'a str,
    current_piece: Option<Piece>,
    hold_piece: Option<Piece>,
    field_text: &str,
) -> Option<&'a str> {
    if let Some(piece) = current_piece
        && let Some(operation) = find_pre_clear_operation_for_piece(line, piece, field_text)
    {
        return Some(operation);
    }
    hold_piece.and_then(|piece| find_pre_clear_operation_for_piece(line, piece, field_text))
}

fn find_pre_clear_operation_for_piece<'a>(
    line: &'a str,
    piece: Piece,
    field_text: &str,
) -> Option<&'a str> {
    let operation = line.trim().split(';').next()?;
    (operation_piece(operation) == Some(piece)
        && operation_fits_initial_field(operation, field_text))
    .then_some(operation)
}

fn operation_piece(operation: &str) -> Option<Piece> {
    operation
        .split(',')
        .next()
        .and_then(|value| value.chars().next())
        .and_then(Piece::from_char)
}

fn operation_fits_initial_field(operation: &str, field_text: &str) -> bool {
    let occupied = parse_sfinder_field(field_text);
    let Some((piece, rotation, axis_x, axis_y)) = parse_operation(operation) else {
        return false;
    };
    sfinder_blocks(piece, rotation).into_iter().all(|(dx, dy)| {
        let x = axis_x + dx;
        let y = axis_y + dy;
        if x < 0 || !(0..occupied.len() as i32).contains(&y) {
            return false;
        }
        let row = &occupied[y as usize];
        x < row.len() as i32 && !row[x as usize]
    })
}

fn parse_operation(operation: &str) -> Option<(Piece, Rotation, i32, i32)> {
    let parts = operation.split(',').collect::<Vec<_>>();
    if parts.len() != 4 {
        return None;
    }
    Some((
        parts[0].chars().next().and_then(Piece::from_char)?,
        parse_sfinder_rotation(parts[1])?,
        parts[2].parse().ok()?,
        parts[3].parse().ok()?,
    ))
}

fn parse_sfinder_field(field_text: &str) -> Vec<Vec<bool>> {
    let rows = field_text.lines().skip(1).collect::<Vec<_>>();
    rows.iter()
        .rev()
        .map(|row| row.chars().map(|cell| cell != '_' && cell != ' ').collect())
        .collect()
}

fn parse_sfinder_rotation(value: &str) -> Option<Rotation> {
    match value {
        "0" => Some(Rotation::North),
        "R" => Some(Rotation::East),
        "2" => Some(Rotation::South),
        "L" => Some(Rotation::West),
        _ => None,
    }
}

fn sfinder_blocks(piece: Piece, rotation: Rotation) -> [(i32, i32); 4] {
    let base = match piece {
        Piece::T => [(0, 0), (-1, 0), (1, 0), (0, 1)],
        Piece::I => [(0, 0), (-1, 0), (1, 0), (2, 0)],
        Piece::L => [(0, 0), (-1, 0), (1, 0), (1, 1)],
        Piece::J => [(0, 0), (-1, 0), (1, 0), (-1, 1)],
        Piece::S => [(0, 0), (-1, 0), (0, 1), (1, 1)],
        Piece::Z => [(0, 0), (1, 0), (0, 1), (-1, 1)],
        Piece::O => [(0, 0), (1, 0), (0, 1), (1, 1)],
    };
    base.map(|(x, y)| match rotation {
        Rotation::North => (x, y),
        Rotation::East => (y, -x),
        Rotation::South => (-x, -y),
        Rotation::West => (-y, x),
    })
}

impl TetriLab {
    pub(crate) fn solver_pattern_states(&self, pattern: &str) -> Vec<Vec<Cell>> {
        let mut board = self.board.clone();
        let mut states = vec![board.clone()];
        for operation in pattern
            .split(';')
            .map(str::trim)
            .filter(|part| !part.is_empty())
        {
            for (x, y, piece) in parse_operation_cells(operation, self.height) {
                if x < self.width && y < self.height {
                    board[y * self.width + x] = Cell::Piece(piece);
                }
            }
            clear_preview_lines(&mut board, self.width, self.height);
            states.push(board.clone());
        }
        states
    }
}

fn clear_preview_lines(board: &mut Vec<Cell>, width: usize, height: usize) {
    let kept = board
        .chunks_exact(width)
        .filter(|row| !row.iter().all(|cell| is_solver_block(*cell)))
        .flat_map(|row| row.iter().copied())
        .collect::<Vec<_>>();
    let cleared_rows = height.saturating_sub(kept.len() / width);
    let mut next = vec![Cell::Empty; cleared_rows * width];
    next.extend(kept);
    *board = next;
}
