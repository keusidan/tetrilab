use super::*;

mod history;

impl TetriLab {
    pub(crate) fn elapsed_play_secs(&self) -> f32 {
        if let Some(stopped) = self.stopped_play_secs {
            return stopped;
        }
        self.play_started_at
            .map(|started| started.elapsed().as_secs_f32())
            .unwrap_or(0.0)
    }

    pub(crate) fn pps(&self) -> f32 {
        let elapsed = self.elapsed_play_secs();
        if elapsed <= f32::EPSILON {
            0.0
        } else {
            self.stats.pieces as f32 / elapsed
        }
    }

    pub(crate) fn record_input(&mut self) {
        if self.play_mode {
            self.input_count += 1;
        }
    }

    pub(crate) fn set_binding(&mut self, target: KeyBindingTarget, key: BindKey) {
        match target {
            KeyBindingTarget::MoveLeft => self.settings.key_bindings.move_left = key,
            KeyBindingTarget::MoveRight => self.settings.key_bindings.move_right = key,
            KeyBindingTarget::SoftDrop => self.settings.key_bindings.soft_drop = key,
            KeyBindingTarget::HardDrop => self.settings.key_bindings.hard_drop = key,
            KeyBindingTarget::RotateCw => self.settings.key_bindings.rotate_cw = key,
            KeyBindingTarget::RotateCcw => self.settings.key_bindings.rotate_ccw = key,
            KeyBindingTarget::Rotate180 => self.settings.key_bindings.rotate_180 = key,
            KeyBindingTarget::Hold => self.settings.key_bindings.hold = key,
        }
        self.save_settings();
    }

    pub(crate) fn reset_play_stats(&mut self) {
        self.stats = Stats::default();
        self.input_count = 0;
        self.stopped_play_secs = None;
        self.play_started_at = self.play_mode.then(Instant::now);
    }

    pub(crate) fn reset_game(&mut self) {
        let keep_playing = self.play_mode;
        self.board.fill(Cell::Empty);
        self.hold = None;
        self.active = None;
        self.can_hold = true;
        self.stats = Stats::default();
        self.input_count = 0;
        self.history.clear();
        self.future.clear();
        self.piece_history.clear();
        self.piece_future.clear();
        self.lock_started_at = None;
        self.master_last_action_at = None;
        self.master_rotation_count = 0;
        self.buffered_action = None;
        self.horizontal_priority = None;
        self.normalize_cheese_hole_columns();
        self.cheese_hole = self.first_allowed_cheese_hole();
        self.seed = rand::thread_rng().r#gen();
        self.rng = StdRng::seed_from_u64(self.seed);
        self.queue.clear();
        self.refill_queue();
        match self.mode {
            Mode::Cheese => self.replenish_cheese(),
            Mode::FourWide => self.apply_wide_template(),
            Mode::PerfectClear => self.configure_pc_queue(),
            Mode::Training | Mode::Master => {}
        }
        self.sync_text_fields();
        self.stopped_play_secs = None;
        self.play_started_at = keep_playing.then(Instant::now);
        if keep_playing {
            self.spawn_next();
            self.status = "New game".to_owned();
        } else {
            self.status = "Reset".to_owned();
        }
    }

    pub(crate) fn stop_play_timer(&mut self) {
        if self.stopped_play_secs.is_none() {
            self.stopped_play_secs = Some(self.elapsed_play_secs());
        }
        self.play_started_at = None;
    }

    pub(crate) fn save_settings(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.settings) {
            let _ = fs::write(SETTINGS_PATH, json);
        }
    }

    pub(crate) fn refill_queue(&mut self) {
        while self.queue.len() < 32 {
            match self.bag_mode {
                BagMode::SevenBag => {
                    let mut bag = PIECES;
                    bag.shuffle(&mut self.rng);
                    self.queue.extend(bag);
                }
                BagMode::FourteenBag => {
                    let mut bag = Vec::from(PIECES);
                    bag.extend(PIECES);
                    bag.shuffle(&mut self.rng);
                    self.queue.extend(bag);
                }
                BagMode::Random => {
                    self.queue
                        .push_back(PIECES[self.rng.gen_range(0..PIECES.len())]);
                }
                BagMode::FixedList => {
                    let list: Vec<_> = self
                        .fixed_list
                        .chars()
                        .filter_map(Piece::from_char)
                        .collect();
                    if list.is_empty() {
                        self.queue.extend(PIECES);
                    } else {
                        self.queue.push_back(list[self.fixed_index % list.len()]);
                        self.fixed_index += 1;
                    }
                }
            }
        }
        self.sync_text_fields();
    }

    pub(crate) fn shuffle_queue(&mut self) {
        self.push_history();
        let mut items: Vec<_> = self.queue.drain(..).collect();
        items.shuffle(&mut self.rng);
        self.queue.extend(items);
        self.sync_text_fields();
        self.status = "Queue shuffled".to_owned();
    }

    pub(crate) fn reseed(&mut self) {
        self.push_history();
        self.seed = rand::thread_rng().r#gen();
        self.rng = StdRng::seed_from_u64(self.seed);
        self.queue.clear();
        self.refill_queue();
        self.status = format!("Seed {}", self.seed);
    }
}
