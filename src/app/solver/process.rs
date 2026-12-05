use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use super::path_result::{
    PathResultExcerpt, is_path_solution_line, parse_operation_cells, read_path_result_excerpt,
};
use super::*;

pub(super) fn run_solution_finder(
    request: SFinderRequest,
    mode: SolverMode,
) -> Result<SFinderOutput, String> {
    let solver = find_solver().ok_or_else(solver_missing_message)?;
    let work_dir = request_dir()?;
    fs::create_dir_all(&work_dir)
        .map_err(|err| format!("Failed to create solver work directory: {err}"))?;

    let field_path = work_dir.join("field.txt");
    let patterns_path = work_dir.join("patterns.txt");
    let output_base = work_dir.join("result");
    fs::write(&field_path, &request.field_text)
        .map_err(|err| format!("Failed to write solution-finder field file: {err}"))?;
    fs::write(&patterns_path, &request.patterns_text)
        .map_err(|err| format!("Failed to write solution-finder patterns file: {err}"))?;

    let mut command = solver.command();
    command
        .arg("path")
        .arg("--field-path")
        .arg(&field_path)
        .arg("--patterns-path")
        .arg(&patterns_path)
        .arg("--clear-line")
        .arg(request.target_lines.to_string())
        .arg("--hold")
        .arg("use")
        .arg("--threads")
        .arg("-1")
        .arg("--log-path")
        .arg(null_log_path())
        .arg("--key")
        .arg("none")
        .arg("--max-layer")
        .arg("1")
        .arg("--output-base")
        .arg(&output_base);
    if let Solver::Java(_) = &solver {
        // tetris-finger writes fumens only; solution-finder is asked for CSV.
        command.arg("--format").arg("csv");
    }
    let output = command
        .output()
        .map_err(|err| format!("Failed to run {}: {err}", solver.describe()))?;
    if let Solver::Finger(bin) = &solver {
        fumen_result_to_operations(bin, &output_base)?;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let path_result = read_path_result_excerpt(
        &output_base,
        request.current_piece,
        request.hold_piece,
        &request.field_text,
    )?;
    let combined = format_solver_output(
        &solver,
        &field_path,
        &patterns_path,
        &request.history_fumen,
        &request.patterns_text,
        &stdout,
        &stderr,
        path_result.as_ref(),
    );

    if !output.status.success() {
        return Err(format!(
            "{} exited with status {}.\n\n{combined}",
            solver.name(),
            output.status
        ));
    }

    let found = match mode {
        SolverMode::CheckOnly | SolverMode::FindPath => path_result
            .as_ref()
            .is_some_and(|result| result.excerpt.lines().any(is_path_solution_line)),
    };
    let solution = if found {
        path_result
            .as_ref()
            .and_then(|result| result.selected_operation.as_deref())
            .map(|operation| parse_operation_cells(operation, request.board_height))
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    Ok(SFinderOutput {
        text: if found {
            combined
        } else {
            format!("No All Clear found by {}.\n\n{combined}", solver.name())
        },
        found,
        solution,
        result_files: path_result
            .as_ref()
            .map(|result| result.result_files.clone())
            .unwrap_or_default(),
        result_patterns: path_result
            .map(|result| result.patterns)
            .unwrap_or_default(),
        cache_key: request.cache_key,
    })
}

/// tetris-finger writes one fumen per solution (`result_unique.txt`); convert them to
/// the `P,R,x,y;...` operation lines the rest of tetrilab reads (`result_unique.csv`).
fn fumen_result_to_operations(bin: &Path, output_base: &Path) -> Result<(), String> {
    let name = output_base.file_name().and_then(|name| name.to_str()).unwrap_or("result");
    let fumens = output_base.with_file_name(format!("{name}_unique.txt"));
    let operations = output_base.with_file_name(format!("{name}_unique.csv"));
    if !fumens.is_file() {
        return Ok(());
    }
    let output = Command::new(bin)
        .arg("util")
        .arg("fumen")
        .arg("--mode")
        .arg("ops")
        .arg("--field-path")
        .arg(&fumens)
        .arg("--log-path")
        .arg(null_log_path())
        .output()
        .map_err(|err| format!("Failed to read tetris-finger fumens: {err}"))?;
    if !output.status.success() {
        return Err(format!(
            "tetris-finger could not read its fumens: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    fs::write(&operations, &output.stdout)
        .map_err(|err| format!("Failed to write solver operations: {err}"))
}

fn null_log_path() -> &'static str {
    if cfg!(windows) { "NUL" } else { "/dev/null" }
}

/// The external PC solver: tetris-finger (Rust rewrite of solution-finder's `path`,
/// same CLI, fumen output) when available, otherwise solution-finder via java.
enum Solver {
    Finger(PathBuf),
    Java(PathBuf),
}

impl Solver {
    fn command(&self) -> Command {
        match self {
            Solver::Finger(bin) => Command::new(bin),
            Solver::Java(jar) => {
                let mut command = Command::new("java");
                command.arg("-jar").arg(jar);
                command
            }
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Solver::Finger(_) => "tetris-finger",
            Solver::Java(_) => "solution-finder",
        }
    }

    fn describe(&self) -> String {
        match self {
            Solver::Finger(bin) => format!("tetris-finger ({})", bin.display()),
            Solver::Java(jar) => format!("solution-finder via java ({})", jar.display()),
        }
    }
}

/// `TETRILAB_SOLVER=java` forces solution-finder; `TETRILAB_SOLVER=finger` forces tetris-finger.
fn find_solver() -> Option<Solver> {
    let preference = env::var("TETRILAB_SOLVER").unwrap_or_default().to_ascii_lowercase();
    let finger = || tetris_finger_bin().map(Solver::Finger);
    let java = || solution_finder_jar().map(Solver::Java);
    match preference.as_str() {
        "java" | "sfinder" | "solution-finder" => java(),
        "finger" | "tetris-finger" => finger(),
        _ => finger().or_else(java),
    }
}

fn tetris_finger_bin() -> Option<PathBuf> {
    if let Ok(path) = env::var("TETRILAB_FINGER_BIN") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let exe = if cfg!(windows) { "tetris-finger.exe" } else { "tetris-finger" };
    [
        "vendor/tetris-finger/target/release",
        "../tetris-finger/target/release",
        "vendor/tetris-finger",
        ".",
    ]
    .into_iter()
    .map(|dir| Path::new(dir).join(exe))
    .find(|path| path.is_file())
}

fn solution_finder_jar() -> Option<PathBuf> {
    if let Ok(path) = env::var("TETRILAB_SFINDER_JAR") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    [
        "vendor/solution-finder/release/sfinder.jar",
        "vendor/solution-finder/distribution/sfinder.jar",
        "vendor/solution-finder/build/libs/solution-finder-1.43.jar",
        "vendor/solution-finder/build/libs/solution-finder.jar",
        "sfinder.jar",
    ]
    .into_iter()
    .map(PathBuf::from)
    .find(|path| path.is_file())
}

fn solver_missing_message() -> String {
    [
        "No solver was found (tetris-finger or sfinder.jar).",
        "",
        "tetris-finger (recommended): build it with `cargo build --release` and place it at",
        "  ../tetris-finger/target/release/tetris-finger",
        "  vendor/tetris-finger/target/release/tetris-finger",
        "or set TETRILAB_FINGER_BIN to an explicit binary path.",
        "",
        "solution-finder (fallback, needs java): place the jar at",
        "  vendor/solution-finder/release/sfinder.jar",
        "  vendor/solution-finder/build/libs/solution-finder-1.43.jar",
        "or set TETRILAB_SFINDER_JAR to an explicit jar path.",
    ]
    .join("\n")
}

fn request_dir() -> Result<PathBuf, String> {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|err| format!("System clock error: {err}"))?
        .as_millis();
    Ok(PathBuf::from("target")
        .join("sfinder")
        .join(millis.to_string()))
}

fn format_solver_output(
    solver: &Solver,
    field_path: &Path,
    patterns_path: &Path,
    history_fumen: &str,
    history_pieces: &str,
    stdout: &str,
    stderr: &str,
    path_result: Option<&PathResultExcerpt>,
) -> String {
    let mut text = format!(
        "solver command\n  solver: {}\n  field: {}\n  patterns: {}\n\nsearch history key\n  fumen: {history_fumen}\n  pieces: {}\n\n",
        solver.describe(),
        field_path.display(),
        patterns_path.display(),
        history_pieces.trim()
    );
    append_section(&mut text, "stdout", stdout);
    append_section(&mut text, "stderr", stderr);
    if let Some(result) = path_result.filter(|result| !result.excerpt.trim().is_empty()) {
        text.push_str("path result excerpt\n");
        text.push_str(result.excerpt.trim());
    }
    text
}

fn append_section(output: &mut String, title: &str, content: &str) {
    if content.trim().is_empty() {
        return;
    }
    output.push_str(title);
    output.push('\n');
    output.push_str(content.trim());
    output.push_str("\n\n");
}
