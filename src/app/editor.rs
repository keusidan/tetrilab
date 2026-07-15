use super::*;

mod board_ops;
mod board_view;

impl TetriLab {
    pub(crate) fn apply_mode_template(&mut self) {
        self.push_history();
        self.active = None;
        self.hold = None;
        self.can_hold = true;
        self.lock_started_at = None;
        self.board.fill(Cell::Empty);
        self.normalize_cheese_hole_columns();
        self.cheese_hole = self.first_allowed_cheese_hole();
        match self.mode {
            Mode::Training => {}
            Mode::Cheese => self.replenish_cheese(),
            Mode::FourWide => self.apply_wide_template(),
            Mode::Master => {}
            Mode::PerfectClear => {
                self.pc_goal = self.pc_goal.clamp(1, 7);
                self.configure_pc_queue();
            }
        }
        self.stats = Stats::default();
        self.input_count = 0;
        self.stopped_play_secs = None;
        self.play_started_at = self.play_mode.then(Instant::now);
        if self.play_mode {
            self.spawn_next();
        }
        self.status = "Mode template applied".to_owned();
    }

    pub(crate) fn apply_wide_template(&mut self) {
        self.reinforce_wide_walls();
        self.add_wide_center_starter();
    }

    pub(crate) fn reinforce_wide_walls(&mut self) {
        if self.width <= 6 {
            return;
        }
        for y in 0..self.height {
            for x in 0..3 {
                self.set_cell(x, y, Cell::Garbage);
            }
            for x in self.width - 3..self.width {
                self.set_cell(x, y, Cell::Garbage);
            }
        }
    }

    fn add_wide_center_starter(&mut self) {
        if self.width <= 6 || self.height == 0 {
            return;
        }
        let center_start = 3;
        let center_end = self.width - 3;
        let mut cols = (center_start..center_end).collect::<Vec<_>>();
        cols.shuffle(&mut self.rng);
        let y = self.height - 1;
        for x in cols.into_iter().take(3) {
            self.set_cell(x, y, Cell::Garbage);
        }
    }

    pub(crate) fn configure_pc_queue(&mut self) {
        self.pc_goal = self.pc_goal.clamp(1, 7);
        let consumed = (self.pc_goal - 1) * 10;
        self.pc_bag_left = (7 - consumed % 7) % 7;
        self.queue.clear();
        if self.pc_bag_left > 0 {
            let mut leftover_bag = PIECES;
            leftover_bag.shuffle(&mut self.rng);
            self.queue
                .extend(leftover_bag.into_iter().take(self.pc_bag_left));
        }
        self.refill_queue();
        self.sync_text_fields();
    }

    pub(crate) fn maybe_raise_cheese(&mut self, cleared: usize, combo_was_active: bool) {
        if self.mode != Mode::Cheese || self.stats.top_out {
            return;
        }
        let should_raise = if self.settings.cheese_auto_enabled {
            cleared > 0
        } else {
            cleared == 0 && combo_was_active
        };
        if should_raise {
            self.replenish_cheese();
        }
    }

    pub(crate) fn replenish_cheese(&mut self) {
        let target = self.settings.cheese_rise_rows.min(self.height);
        let current = self.current_cheese_rows().min(target);
        if target > current {
            self.raise_cheese(target - current);
        }
    }

    pub(crate) fn raise_cheese(&mut self, rows: usize) {
        let rows = rows.min(self.height);
        if rows == 0 {
            return;
        }
        if self
            .board
            .iter()
            .take(rows * self.width)
            .any(|cell| matches!(cell, Cell::Piece(_) | Cell::Garbage))
        {
            self.stats.top_out = true;
            self.stop_play_timer();
        }
        let mut next = Vec::with_capacity(self.board.len());
        next.extend_from_slice(&self.board[rows * self.width..]);
        for _ in 0..rows {
            let hole = self.next_cheese_hole();
            for x in 0..self.width {
                next.push(if x == hole {
                    Cell::Empty
                } else {
                    Cell::Garbage
                });
            }
        }
        self.board = next;
    }

    fn next_cheese_hole(&mut self) -> usize {
        self.normalize_cheese_hole_columns();
        let allowed = self.allowed_cheese_holes();
        if allowed.is_empty() {
            self.cheese_hole = self.cheese_hole.min(self.width - 1);
            return self.cheese_hole;
        }
        if !allowed.contains(&self.cheese_hole) {
            self.cheese_hole = allowed[self.rng.gen_range(0..allowed.len())];
            return self.cheese_hole;
        }
        let should_change = self
            .rng
            .gen_bool((self.settings.cheese_hole_change_percent / 100.0).clamp(0.0, 1.0) as f64);
        if should_change && allowed.len() > 1 {
            let choices = allowed
                .into_iter()
                .filter(|hole| *hole != self.cheese_hole)
                .collect::<Vec<_>>();
            self.cheese_hole = choices[self.rng.gen_range(0..choices.len())];
        }
        self.cheese_hole
    }

    pub(crate) fn normalize_cheese_hole_columns(&mut self) {
        self.settings.cheese_hole_columns.resize(self.width, true);
        self.settings.cheese_hole_columns.truncate(self.width);
        if !self
            .settings
            .cheese_hole_columns
            .iter()
            .any(|enabled| *enabled)
            && !self.settings.cheese_hole_columns.is_empty()
        {
            self.settings.cheese_hole_columns[self.width / 2] = true;
        }
    }

    fn allowed_cheese_holes(&self) -> Vec<usize> {
        self.settings
            .cheese_hole_columns
            .iter()
            .take(self.width)
            .enumerate()
            .filter_map(|(x, enabled)| enabled.then_some(x))
            .collect()
    }

    pub(crate) fn first_allowed_cheese_hole(&self) -> usize {
        self.settings
            .cheese_hole_columns
            .iter()
            .take(self.width)
            .position(|enabled| *enabled)
            .unwrap_or(0)
    }

    fn current_cheese_rows(&self) -> usize {
        (0..self.height)
            .rev()
            .take_while(|y| self.is_cheese_row(*y))
            .count()
    }

    fn is_cheese_row(&self, y: usize) -> bool {
        let row = &self.board[y * self.width..(y + 1) * self.width];
        row.iter()
            .all(|cell| matches!(cell, Cell::Garbage | Cell::Empty | Cell::Highlight))
            && row.iter().any(|cell| *cell == Cell::Garbage)
    }
}
