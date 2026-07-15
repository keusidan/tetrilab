use std::env;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const WIDTH: usize = 10;
const MAX_HEIGHT: usize = 23;

/// Encodes a solution-finder field through knewjade/tetris-fumen.
/// Occupied cells are normalized to gray because colours do not affect search.
pub(crate) fn encode_single_page(field_text: &str) -> Result<String, String> {
    let field = normalized_field(field_text)?;
    encode_field(&field)
}

/// Encodes a colored 10-wide field as one fumen page.
pub(crate) fn encode_colored_page(rows: &[String]) -> Result<String, String> {
    if rows.is_empty() || rows.len() > MAX_HEIGHT {
        return Err("Fumen supports between 1 and 23 field rows.".to_owned());
    }
    if rows.iter().any(|row| {
        row.chars().count() != WIDTH
            || row
                .chars()
                .any(|value| value != '_' && value != 'X' && !is_piece_char(value))
    }) {
        return Err("Fumen field contains an invalid row or cell.".to_owned());
    }
    let mut field = rows.join("\n");
    field.push('\n');
    encode_field(&field)
}

fn is_piece_char(value: char) -> bool {
    matches!(
        value.to_ascii_uppercase(),
        'I' | 'J' | 'L' | 'O' | 'S' | 'T' | 'Z'
    )
}

fn encode_field(field: &str) -> Result<String, String> {
    let helper = helper_path().ok_or_else(|| {
        "tetris-fumen helper was not found at scripts/tetris_fumen_encode.js.".to_owned()
    })?;
    let node = env::var("TETRILAB_NODE").unwrap_or_else(|_| "node".to_owned());
    let mut child = Command::new(node)
        .arg(helper)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("Failed to start tetris-fumen via Node.js: {error}"))?;
    child
        .stdin
        .take()
        .ok_or_else(|| "Failed to open tetris-fumen input.".to_owned())?
        .write_all(field.as_bytes())
        .map_err(|error| format!("Failed to send field to tetris-fumen: {error}"))?;

    let output = child
        .wait_with_output()
        .map_err(|error| format!("Failed to wait for tetris-fumen: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "tetris-fumen failed. Build vendor/tetris-fumen with `npm install --legacy-peer-deps` and `npm run build`.\n{}",
            stderr.trim()
        ));
    }
    let fumen = String::from_utf8(output.stdout)
        .map_err(|error| format!("tetris-fumen returned invalid UTF-8: {error}"))?;
    let fumen = fumen.trim();
    if !fumen.starts_with("v115@") {
        return Err("tetris-fumen did not return a v115 fumen.".to_owned());
    }
    Ok(fumen.to_owned())
}

/// Decodes the first page of a fumen or a URL containing one through
/// knewjade/tetris-fumen. Returned rows are ordered from top to bottom.
pub(crate) fn decode_first_page(source: &str) -> Result<Vec<String>, String> {
    let helper = decode_helper_path().ok_or_else(|| {
        "tetris-fumen helper was not found at scripts/tetris_fumen_decode.js.".to_owned()
    })?;
    let node = env::var("TETRILAB_NODE").unwrap_or_else(|_| "node".to_owned());
    let mut child = Command::new(node)
        .arg(helper)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("Failed to start tetris-fumen via Node.js: {error}"))?;
    child
        .stdin
        .take()
        .ok_or_else(|| "Failed to open tetris-fumen input.".to_owned())?
        .write_all(source.as_bytes())
        .map_err(|error| format!("Failed to send fumen to tetris-fumen: {error}"))?;

    let output = child
        .wait_with_output()
        .map_err(|error| format!("Failed to wait for tetris-fumen: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("tetris-fumen failed: {}", stderr.trim()));
    }
    let rows: Vec<String> = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("tetris-fumen returned invalid field data: {error}"))?;
    if rows.is_empty()
        || rows.len() > MAX_HEIGHT
        || rows.iter().any(|row| row.chars().count() != WIDTH)
    {
        return Err("tetris-fumen returned an invalid first page field.".to_owned());
    }
    Ok(rows)
}

fn normalized_field(field_text: &str) -> Result<String, String> {
    let mut lines = field_text.lines();
    let declared_height = lines
        .next()
        .ok_or_else(|| "Fumen source field is empty.".to_owned())?
        .trim()
        .parse::<usize>()
        .map_err(|_| "Fumen source field has an invalid height.".to_owned())?;
    let rows = lines
        .filter(|line| !line.trim().is_empty())
        .collect::<Vec<_>>();
    if rows.len() != declared_height || rows.len() > MAX_HEIGHT {
        return Err("Fumen supports a maximum field height of 23 rows.".to_owned());
    }
    if rows.iter().any(|row| row.chars().count() != WIDTH) {
        return Err("Fumen supports 10-wide fields only.".to_owned());
    }

    let mut output = String::new();
    for row in rows {
        for value in row.chars() {
            output.push(if value == '_' || value == ' ' {
                '_'
            } else {
                'X'
            });
        }
        output.push('\n');
    }
    Ok(output)
}

fn helper_path() -> Option<PathBuf> {
    if let Ok(path) = env::var("TETRILAB_TETRIS_FUMEN_HELPER") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    ["scripts/tetris_fumen_encode.js"]
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
}

fn decode_helper_path() -> Option<PathBuf> {
    if let Ok(path) = env::var("TETRILAB_TETRIS_FUMEN_DECODER") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    ["scripts/tetris_fumen_decode.js"]
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_encoder_creates_one_empty_page() {
        let fumen =
            encode_single_page("4\n__________\n__________\n__________\n__________\n").unwrap();
        assert_eq!(fumen, "v115@vhAAgH");
    }

    #[test]
    fn search_history_ignores_original_block_colours() {
        assert_eq!(
            encode_single_page("1\nX_________\n").unwrap(),
            encode_single_page("1\nT_________\n").unwrap()
        );
    }

    #[test]
    fn official_decoder_reads_the_first_page() {
        let fumen = encode_single_page("1\nX_________\n").unwrap();
        let rows = decode_first_page(&fumen).unwrap();
        assert_eq!(rows.len(), 20);
        assert_eq!(rows.last().unwrap(), "X_________");
    }

    #[test]
    fn official_decoder_includes_the_first_page_operation() {
        let rows = decode_first_page(
            "https://harddrop.com/fumen/?v115@vhGRQYHAvItJEJmhCAUGJKJJvMJTNJGBJFKYPAUEzPEJG98AQmqhECDdCA",
        )
        .unwrap();
        assert_eq!(&rows.last().unwrap()[3..7], "IIII");
    }

    #[test]
    fn colored_page_export_preserves_piece_colors() {
        let mut rows = vec!["__________".to_owned(); 20];
        rows[19] = "IJLOSTZX__".to_owned();
        let fumen = encode_colored_page(&rows).unwrap();
        assert_eq!(decode_first_page(&fumen).unwrap(), rows);
    }
}
