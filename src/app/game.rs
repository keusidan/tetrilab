use super::input::frames_to_ms;
use super::*;

mod lock;
mod rotation;

impl TetriLab {
    pub(crate) fn spawn_next(&mut self) {
        self.refill_queue();
        let Some(piece) = self.queue.pop_front() else {
            return;
        };
        let active = ActivePiece {
            piece,
            x: self.width as i32 / 2 - 2,
            y: -2,
            rot: Rotation::North,
            last_rotate: false,
        };
        if self.collides(&active) {
            self.stats.top_out = true;
            self.active = Some(active);
            self.stop_play_timer();
            self.status = "TOP OUT".to_owned();
            self.assets.play_sfx("topout", self.settings.volume);
        } else {
            self.active = Some(active);
            self.can_hold = true;
            if self.mode == Mode::Master {
                self.apply_20g_gravity();
                self.reset_master_lock_tracking();
            } else {
                let _ = self.try_move(0, 1);
                self.update_lock_timer();
            }
            self.push_piece_checkpoint();
            self.flush_buffered_action();
        }
        self.sync_text_fields();
    }

    pub(crate) fn blocks(piece: Piece, rot: Rotation) -> [(i32, i32); 4] {
        if piece == Piece::I {
            return match rot {
                Rotation::North => [(0, 1), (1, 1), (2, 1), (3, 1)],
                Rotation::East => [(2, 0), (2, 1), (2, 2), (2, 3)],
                Rotation::South => [(0, 2), (1, 2), (2, 2), (3, 2)],
                Rotation::West => [(1, 0), (1, 1), (1, 2), (1, 3)],
            };
        }
        let base = match piece {
            Piece::I => unreachable!(),
            Piece::J => [(0, 0), (0, 1), (1, 1), (2, 1)],
            Piece::L => [(2, 0), (0, 1), (1, 1), (2, 1)],
            Piece::O => [(1, 0), (2, 0), (1, 1), (2, 1)],
            Piece::S => [(1, 0), (2, 0), (0, 1), (1, 1)],
            Piece::T => [(1, 0), (0, 1), (1, 1), (2, 1)],
            Piece::Z => [(0, 0), (1, 0), (1, 1), (2, 1)],
        };
        if piece == Piece::O {
            return base;
        }
        base.map(|(x, y)| match rot {
            Rotation::North => (x, y),
            Rotation::East => (2 - y, x),
            Rotation::South => (2 - x, 2 - y),
            Rotation::West => (y, 2 - x),
        })
    }

    pub(crate) fn active_cells(active: &ActivePiece) -> [(i32, i32); 4] {
        Self::blocks(active.piece, active.rot).map(|(x, y)| (active.x + x, active.y + y))
    }

    pub(crate) fn collides(&self, active: &ActivePiece) -> bool {
        Self::active_cells(active).iter().any(|&(x, y)| {
            x < 0
                || x >= self.width as i32
                || y >= self.height as i32
                || (y >= 0 && self.cell(x, y) != Cell::Empty && self.cell(x, y) != Cell::Highlight)
        })
    }

    pub(crate) fn try_move(&mut self, dx: i32, dy: i32) -> bool {
        if let Some(active) = self.active.clone() {
            let moved = ActivePiece {
                x: active.x + dx,
                y: active.y + dy,
                last_rotate: false,
                ..active
            };
            if !self.collides(&moved) {
                self.active = Some(moved);
                return true;
            }
        }
        false
    }

    pub(crate) fn is_active_grounded(&self) -> bool {
        let Some(active) = self.active.clone() else {
            return false;
        };
        self.collides(&ActivePiece {
            y: active.y + 1,
            ..active
        })
    }

    pub(crate) fn update_lock_timer(&mut self) {
        if self.active.is_none() || self.stats.top_out {
            self.lock_started_at = None;
            return;
        }
        if self.is_active_grounded() {
            if self.lock_started_at.is_none() {
                self.lock_started_at = Some(Instant::now());
            }
        } else {
            self.lock_started_at = None;
        }
    }

    pub(crate) fn reset_lock_timer_if_grounded(&mut self) {
        if self.is_active_grounded() {
            self.lock_started_at = Some(Instant::now());
        } else {
            self.lock_started_at = None;
        }
    }

    pub(crate) fn play_move(&mut self, dx: i32, dy: i32) {
        if self.active.is_none() || self.stats.top_out {
            return;
        }
        self.push_history();
        if self.try_move(dx, dy) {
            self.record_input();
            self.assets.play_sfx(
                if dy > 0 { "softdrop" } else { "move" },
                self.settings.volume,
            );
            if self.mode == Mode::Master && dx != 0 {
                self.apply_20g_gravity();
                self.record_master_action(false);
            } else {
                self.reset_lock_timer_if_grounded();
            }
        } else if dy > 0 {
            self.record_input();
            self.update_lock_timer();
            let _ = self.history.pop();
        } else {
            let _ = self.history.pop();
        }
    }

    pub(crate) fn play_soft_drop(&mut self) {
        if self.active.is_none() || self.stats.top_out {
            return;
        }
        if self.settings.sdf_infinite || self.settings.sdf_multiplier >= 41.0 {
            self.push_history();
            let mut moved = false;
            while self.try_move(0, 1) {
                moved = true;
            }
            if moved {
                self.record_input();
                self.assets.play_sfx("softdrop", self.settings.volume);
                self.update_lock_timer();
            } else {
                let _ = self.history.pop();
            }
            return;
        }
        self.play_move(0, 1);
    }

    pub(crate) fn play_rotate(&mut self, turn: i32) {
        if self.active.is_none() || self.stats.top_out {
            return;
        }
        self.push_history();
        if self.rotate_active(turn) {
            self.record_input();
            self.assets.play_sfx(
                if self.status == "Kick" {
                    "kick"
                } else {
                    "rotate"
                },
                self.settings.volume,
            );
            self.apply_dcd();
            if self.mode == Mode::Master {
                self.apply_20g_gravity();
                self.record_master_action(true);
            } else {
                self.reset_lock_timer_if_grounded();
            }
        } else {
            let _ = self.history.pop();
        }
    }

    pub(crate) fn play_hard_drop(&mut self) {
        if self.active.is_none() || self.stats.top_out {
            return;
        }
        self.record_input();
        self.assets.play_sfx("harddrop", self.settings.volume);
        self.hard_drop();
        self.apply_dcd();
    }

    pub(crate) fn play_hold(&mut self) {
        if self.active.is_some()
            && !self.stats.top_out
            && (self.can_hold || self.settings.infinite_hold)
        {
            self.record_input();
            self.assets.play_sfx("hold", self.settings.volume);
            self.hold();
            self.apply_dcd();
        }
    }

    pub(crate) fn apply_dcd(&mut self) {
        let delay = Duration::from_millis(frames_to_ms(self.settings.dcd_frames));
        if delay.is_zero() {
            return;
        }
        let next_at = Instant::now() + delay;
        if self.left_repeat.held {
            self.left_repeat.next_at = next_at;
        }
        if self.right_repeat.held {
            self.right_repeat.next_at = next_at;
        }
    }

    pub(crate) fn apply_20g_gravity(&mut self) {
        if self.active.is_none() || self.stats.top_out {
            return;
        }
        while self.try_move(0, 1) {}
        self.lock_started_at = None;
    }

    pub(crate) fn reset_master_lock_tracking(&mut self) {
        self.master_last_action_at = Some(Instant::now());
        self.master_rotation_count = 0;
    }

    pub(crate) fn record_master_action(&mut self, rotated: bool) {
        if self.mode != Mode::Master {
            return;
        }
        self.master_last_action_at = Some(Instant::now());
        if rotated {
            self.master_rotation_count = self.master_rotation_count.saturating_add(1);
        }
    }

    pub(crate) fn should_master_lock(&self) -> bool {
        if self.mode != Mode::Master || !self.is_active_grounded() {
            return false;
        }
        self.master_rotation_count >= 20
            || self
                .master_last_action_at
                .is_some_and(|last_action| last_action.elapsed() >= Duration::from_secs(1))
    }

    pub(crate) fn execute_action(&mut self, action: GameAction) {
        if self.active.is_none() {
            self.buffer_action(action);
            return;
        }
        match action {
            GameAction::MoveLeft => self.play_move(-1, 0),
            GameAction::MoveRight => self.play_move(1, 0),
            GameAction::SoftDrop => self.play_soft_drop(),
            GameAction::HardDrop => self.play_hard_drop(),
            GameAction::RotateCw => self.play_rotate(1),
            GameAction::RotateCcw => self.play_rotate(-1),
            GameAction::Rotate180 => self.play_rotate(2),
            GameAction::Hold => self.play_hold(),
        }
    }

    pub(crate) fn buffer_action(&mut self, action: GameAction) {
        self.buffered_action = Some((action, Instant::now()));
    }

    pub(crate) fn flush_buffered_action(&mut self) {
        let Some((action, created_at)) = self.buffered_action else {
            return;
        };
        if created_at.elapsed() > Duration::from_millis(self.settings.input_buffer_ms) {
            self.buffered_action = None;
            return;
        }
        if self.play_mode && !self.stats.top_out && self.active.is_some() {
            self.buffered_action = None;
            self.execute_action(action);
        }
    }
}
