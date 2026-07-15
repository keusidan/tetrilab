use super::*;

impl SFinderOutput {
    pub(super) fn into_task_result(
        self,
        mode: SolverMode,
        target_lines: usize,
    ) -> SolverTaskResult {
        let cache_entry = SolverCacheEntry {
            text: self.text.clone(),
            found: self.found,
            solution: if self.found {
                self.solution.clone()
            } else {
                Vec::new()
            },
            result_files: self.result_files.clone(),
            result_patterns: self.result_patterns.clone(),
        };
        SolverTaskResult {
            status: solver_status(mode, self.found, target_lines),
            text: self.text,
            solution: if self.found {
                self.solution
            } else {
                Vec::new()
            },
            result_files: self.result_files,
            result_patterns: self.result_patterns,
            cache_key: Some(self.cache_key),
            cache_entry: Some(cache_entry),
        }
    }
}

impl SolverCacheEntry {
    pub(super) fn into_task_result(
        self,
        mode: SolverMode,
        target_lines: usize,
    ) -> SolverTaskResult {
        SolverTaskResult {
            status: solver_status(mode, self.found, target_lines),
            text: self.text,
            solution: if self.found {
                self.solution
            } else {
                Vec::new()
            },
            result_files: self.result_files,
            result_patterns: self.result_patterns,
            cache_key: None,
            cache_entry: None,
        }
    }
}

fn solver_status(mode: SolverMode, found: bool, target_lines: usize) -> String {
    match (mode, found) {
        (SolverMode::CheckOnly, true) => "All Clear exists".to_owned(),
        (SolverMode::CheckOnly, false) => "No All Clear found".to_owned(),
        (SolverMode::FindPath, true) => {
            format!("Solver found a {target_lines}-line board clear")
        }
        (SolverMode::FindPath, false) => "Solver found no board clear".to_owned(),
    }
}

pub(super) fn solver_cache_key(fumen: &str, target_lines: usize, patterns_text: &str) -> String {
    format!(
        "{fumen}\nlines:{target_lines}\npieces:{}",
        patterns_text.trim()
    )
}
