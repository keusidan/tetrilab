use std::sync::mpsc;
use std::thread;

use super::*;

mod path_result;
mod process;
mod result;

use process::run_solution_finder;
use result::solver_cache_key;

#[derive(Clone, Copy)]
enum SolverMode {
    CheckOnly,
    FindPath,
}

impl TetriLab {
    pub(crate) fn solver_is_running(&self) -> bool {
        self.solver_receiver.is_some()
    }

    pub(crate) fn check_all_clear_exists(&mut self) {
        self.start_solver_task(SolverMode::CheckOnly);
    }

    pub(crate) fn run_pc_solver(&mut self) {
        self.start_solver_task(SolverMode::FindPath);
    }

    pub(crate) fn poll_solver(&mut self) {
        let Some(receiver) = &self.solver_receiver else {
            return;
        };
        let Ok(result) = receiver.try_recv() else {
            return;
        };
        self.solver_receiver = None;
        self.solver_text = result.text.clone();
        self.status = result.status.clone();
        self.solver_solution = result.solution.clone();
        self.solver_result_files = result.result_files.clone();
        self.solver_result_patterns = result.result_patterns.clone();
        if let (Some(cache_key), Some(cache_entry)) =
            (result.cache_key.clone(), result.cache_entry.clone())
        {
            self.solver_cache.insert(cache_key, cache_entry);
        }
        if let Some(paused) = self.solver_pause.take() {
            self.play_mode = paused.play_mode;
            self.active = paused.active;
            self.can_hold = paused.can_hold;
            self.play_started_at = paused.play_started_at;
            self.stopped_play_secs = paused.stopped_play_secs;
            self.lock_started_at = paused.lock_started_at;
        }
    }

    fn start_solver_task(&mut self, mode: SolverMode) {
        if self.solver_receiver.is_some() {
            return;
        }
        let request = self.create_solution_finder_request();
        let target_lines = self.solver_target_lines;
        if let Ok(request) = &request
            && let Some(cached) = self.solver_cache.get(&request.cache_key).cloned()
        {
            let mut result = cached.into_task_result(mode, target_lines);
            result.text = format!("Loaded from session cache.\n\n{}", result.text);
            self.solver_text = result.text;
            self.status = result.status;
            self.solver_solution = result.solution;
            self.solver_result_files = result.result_files;
            self.solver_result_patterns = result.result_patterns;
            self.solver_log_open = true;
            return;
        }
        let (sender, receiver) = mpsc::channel();

        self.solver_pause = Some(SolverPauseState {
            play_mode: self.play_mode,
            active: self.active.clone(),
            can_hold: self.can_hold,
            play_started_at: self.play_started_at,
            stopped_play_secs: self.stopped_play_secs,
            lock_started_at: self.lock_started_at,
        });
        self.play_mode = false;
        self.active = None;
        self.lock_started_at = None;
        self.left_repeat.held = false;
        self.right_repeat.held = false;
        self.soft_drop_repeat.held = false;
        self.solver_solution.clear();
        self.solver_result_files.clear();
        self.solver_result_patterns.clear();
        self.solver_text = "Searching...".to_owned();
        self.solver_log_open = true;
        self.status = "Searching...".to_owned();
        self.solver_receiver = Some(receiver);

        thread::spawn(move || {
            let message = match request.and_then(|request| run_solution_finder(request, mode)) {
                Ok(output) => output.into_task_result(mode, target_lines),
                Err(error) => SolverTaskResult {
                    text: error,
                    status: "Solver failed".to_owned(),
                    solution: Vec::new(),
                    result_files: Vec::new(),
                    result_patterns: Vec::new(),
                    cache_key: None,
                    cache_entry: None,
                },
            };
            let _ = sender.send(message);
        });
    }

    fn create_solution_finder_request(&self) -> Result<SFinderRequest, String> {
        if self.width != 10 {
            return Err("solution-finder supports 10-wide fields only.".to_owned());
        }
        if self.solver_target_lines == 0 {
            return Err("Target lines must be at least 1.".to_owned());
        }
        if self.solver_target_lines > self.height || self.solver_target_lines > 24 {
            return Err(
                "Target lines exceed the supported solution-finder field height.".to_owned(),
            );
        }

        let top = self.height - self.solver_target_lines;
        if (0..top)
            .any(|y| (0..self.width).any(|x| is_solver_block(self.board[y * self.width + x])))
        {
            return Err(format!(
                "Blocks exist above the bottom {target_lines} target lines. Increase target lines or clear the upper field first.",
                target_lines = self.solver_target_lines
            ));
        }

        let mut occupied = 0usize;
        let mut field_text = format!("{}\n", self.solver_target_lines);
        for y in top..self.height {
            for x in 0..self.width {
                let filled = is_solver_block(self.board[y * self.width + x]);
                occupied += usize::from(filled);
                field_text.push(if filled { 'X' } else { '_' });
            }
            field_text.push('\n');
        }

        let total_cells = self.solver_target_lines * 10;
        let empty_cells = total_cells - occupied;
        if empty_cells % 4 != 0 {
            return Err(format!(
                "The target field has {empty_cells} empty cells, so it cannot be filled by tetrominoes."
            ));
        }

        let pattern_pieces = empty_cells / 4 + 1;
        let patterns_text = self.solution_finder_patterns(pattern_pieces)?;
        let history_fumen = crate::fumen::encode_single_page(&field_text)?;
        let cache_key = solver_cache_key(&history_fumen, self.solver_target_lines, &patterns_text);
        Ok(SFinderRequest {
            field_text,
            patterns_text,
            history_fumen,
            cache_key,
            target_lines: self.solver_target_lines,
            board_height: self.height,
            current_piece: self
                .active
                .as_ref()
                .map(|active| active.piece)
                .or_else(|| self.queue.front().copied()),
            hold_piece: self.hold,
        })
    }

    fn solution_finder_patterns(&self, pattern_pieces: usize) -> Result<String, String> {
        match self.settings.solver_scope {
            SolverScope::CurrentNext => {
                let mut pattern = String::new();
                if let Some(piece) = self.hold {
                    pattern.push(piece.as_char());
                }
                if let Some(active) = &self.active {
                    pattern.push(active.piece.as_char());
                }
                for piece in &self.queue {
                    if pattern.len() >= pattern_pieces {
                        break;
                    }
                    pattern.push(piece.as_char());
                }
                if pattern.len() < pattern_pieces {
                    return Err(format!(
                        "Current queue has {} pieces, but {pattern_pieces} pieces are needed including hold.",
                        pattern.len()
                    ));
                }
                pattern.truncate(pattern_pieces);
                Ok(format!("{pattern}\n"))
            }
            SolverScope::AllSevenBag => {
                let mut parts = Vec::new();
                let mut prefix_count = 0usize;
                for piece in self
                    .hold
                    .into_iter()
                    .chain(self.active.as_ref().map(|active| active.piece))
                {
                    if prefix_count < pattern_pieces {
                        parts.push(piece.as_char().to_string());
                        prefix_count += 1;
                    }
                }
                let mut remaining = pattern_pieces.saturating_sub(prefix_count);
                while remaining >= 7 {
                    parts.push("*!".to_owned());
                    remaining -= 7;
                }
                if remaining > 0 {
                    parts.push(format!("*p{remaining}"));
                }
                Ok(format!("{}\n", parts.join(",")))
            }
        }
    }
}

struct SFinderRequest {
    field_text: String,
    patterns_text: String,
    history_fumen: String,
    cache_key: String,
    target_lines: usize,
    board_height: usize,
    current_piece: Option<Piece>,
    hold_piece: Option<Piece>,
}

struct SFinderOutput {
    text: String,
    found: bool,
    solution: Vec<(usize, usize, Piece)>,
    result_files: Vec<String>,
    result_patterns: Vec<String>,
    cache_key: String,
}

fn is_solver_block(cell: Cell) -> bool {
    matches!(cell, Cell::Garbage | Cell::Piece(_))
}
