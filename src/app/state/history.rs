use super::*;

impl TetriLab {
    pub(crate) fn snapshot(&self) -> Snapshot {
        Snapshot {
            width: self.width,
            height: self.height,
            board: self.board.clone(),
            queue: self.queue.clone(),
            hold: self.hold,
            active: self.active.clone(),
            stats: self.stats.clone(),
            bag_mode: self.bag_mode,
            fixed_list: self.fixed_list.clone(),
            seed: self.seed,
            mode: self.mode,
            pc_goal: self.pc_goal,
            pc_bag_left: self.pc_bag_left,
            input_count: self.input_count,
        }
    }

    pub(crate) fn restore(&mut self, snap: Snapshot) {
        self.solver_solution.clear();
        self.solver_result_files.clear();
        self.solver_result_patterns.clear();
        self.width = snap.width.clamp(4, BOARD_MAX);
        self.height = snap.height.clamp(4, BOARD_MAX);
        self.board = snap.board;
        self.board.resize(self.width * self.height, Cell::Empty);
        self.queue = snap.queue;
        self.hold = snap.hold;
        self.active = snap.active;
        self.stats = snap.stats;
        self.bag_mode = snap.bag_mode;
        self.fixed_list = snap.fixed_list;
        self.seed = snap.seed;
        self.rng = StdRng::seed_from_u64(self.seed);
        self.mode = snap.mode;
        self.pc_goal = snap.pc_goal;
        self.pc_bag_left = snap.pc_bag_left;
        self.input_count = snap.input_count;
        self.sync_text_fields();
    }

    pub(crate) fn push_history(&mut self) {
        self.solver_solution.clear();
        self.solver_result_files.clear();
        self.solver_result_patterns.clear();
        self.history.push(self.snapshot());
        if self.history.len() > MAX_HISTORY {
            self.history.remove(0);
        }
        self.future.clear();
    }

    pub(crate) fn undo(&mut self) {
        if self.play_mode {
            self.undo_piece_checkpoint();
            return;
        }
        if let Some(prev) = self.history.pop() {
            self.future.push(self.snapshot());
            self.restore(prev);
            self.status = "Undo".to_owned();
        }
    }

    pub(crate) fn redo(&mut self) {
        if self.play_mode {
            self.redo_piece_checkpoint();
            return;
        }
        if let Some(next) = self.future.pop() {
            self.history.push(self.snapshot());
            self.restore(next);
            self.status = "Redo".to_owned();
        }
    }

    pub(crate) fn push_piece_checkpoint(&mut self) {
        let snap = self.snapshot();
        if self.piece_history.last() != Some(&snap) {
            self.piece_history.push(snap);
            if self.piece_history.len() > MAX_HISTORY {
                self.piece_history.remove(0);
            }
        }
        self.piece_future.clear();
    }

    pub(crate) fn undo_piece_checkpoint(&mut self) {
        let current = self.snapshot();
        let Some(last) = self.piece_history.last().cloned() else {
            return;
        };
        if current != last {
            self.piece_future.push(current);
            self.restore(last);
            self.status = "Undo".to_owned();
            return;
        }
        if self.piece_history.len() > 1 {
            let popped = self.piece_history.pop().unwrap();
            self.piece_future.push(popped);
            if let Some(prev) = self.piece_history.last().cloned() {
                self.restore(prev);
                self.status = "Undo".to_owned();
            }
        }
    }

    pub(crate) fn redo_piece_checkpoint(&mut self) {
        if let Some(next) = self.piece_future.pop() {
            self.restore(next.clone());
            if self.piece_history.last() != Some(&next) {
                self.piece_history.push(next);
            }
            self.status = "Redo".to_owned();
        }
    }

    pub(crate) fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    pub(crate) fn cell(&self, x: i32, y: i32) -> Cell {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            Cell::Garbage
        } else {
            self.board[self.idx(x as usize, y as usize)]
        }
    }

    pub(crate) fn set_cell(&mut self, x: usize, y: usize, cell: Cell) {
        let idx = self.idx(x, y);
        self.board[idx] = cell;
    }

    pub(crate) fn sync_text_fields(&mut self) {
        self.queue_text = queue_editor_text(
            self.active.as_ref().map(|active| active.piece),
            self.queue.iter().copied(),
        );
        self.hold_text = self
            .hold
            .map(|p| p.as_char().to_string())
            .unwrap_or_default();
    }

    pub(crate) fn apply_queue_text(&mut self) {
        let pieces = self
            .queue_text
            .chars()
            .filter_map(Piece::from_char)
            .collect::<Vec<_>>();
        if pieces.is_empty() {
            self.status = "Queue must contain at least one piece".to_owned();
            self.sync_text_fields();
            return;
        }

        self.push_history();
        let queue_start = if let Some(active) = &mut self.active {
            active.piece = pieces[0];
            1
        } else {
            0
        };
        self.queue = pieces[queue_start..].iter().copied().collect();
        self.refill_queue();
        self.status = "Queue set".to_owned();
    }

    pub(crate) fn apply_hold_text(&mut self) {
        self.push_history();
        self.hold = self.hold_text.chars().find_map(Piece::from_char);
        self.status = "Hold set".to_owned();
    }
}

fn queue_editor_text(active: Option<Piece>, queue: impl IntoIterator<Item = Piece>) -> String {
    active
        .into_iter()
        .chain(queue)
        .enumerate()
        .fold(String::new(), |mut text, (index, piece)| {
            if index > 0 && index % 7 == 0 {
                text.push('/');
            }
            text.push(piece.as_char());
            text
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_editor_includes_current_piece_and_separates_seven_piece_groups() {
        let queue = [
            Piece::J,
            Piece::L,
            Piece::O,
            Piece::S,
            Piece::T,
            Piece::Z,
            Piece::I,
        ];
        assert_eq!(queue_editor_text(Some(Piece::I), queue), "IJLOSTZ/I");
    }
}
