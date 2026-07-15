use super::*;

impl TetriLab {
    pub(crate) fn capture_pending_key_binding(&mut self, ctx: &egui::Context) -> bool {
        let Some(target) = self.pending_key_binding else {
            return false;
        };

        if let Some(key) = ctx.input(|input| {
            input.events.iter().find_map(|event| {
                if let Event::Key {
                    key, pressed: true, ..
                } = event
                {
                    Some(*key)
                } else {
                    None
                }
            })
        }) {
            self.set_binding(target, BindKey::from_egui_key(key));
            self.pending_key_binding = None;
            self.status = format!("Key set: {key:?}");
        }
        true
    }

    pub(crate) fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if self.capture_pending_key_binding(ctx) {
            return;
        }

        ctx.input(|input| {
            if input.key_pressed(Key::C) && input.modifiers.matches_logically(Modifiers::CTRL) {
                self.copy_state_to_clipboard();
            }
            if input.key_pressed(Key::V) && input.modifiers.matches_logically(Modifiers::CTRL) {
                self.paste_state_from_clipboard();
            }
            if input.key_pressed(Key::Z) && input.modifiers.matches_logically(Modifiers::CTRL) {
                self.undo();
            }
            if input.key_pressed(Key::Y) && input.modifiers.matches_logically(Modifiers::CTRL) {
                self.redo();
            }
            let keys = self.settings.key_bindings.clone();
            let no_command = !input.modifiers.ctrl && !input.modifiers.command;

            if !self.play_mode || self.key_config_open {
                return;
            }

            let actions = if no_command {
                actions_from_input(input, &keys)
            } else {
                Vec::new()
            };
            let selected = match self.settings.simultaneous_input_priority {
                SimultaneousInputPriority::Last => actions.last().copied(),
                SimultaneousInputPriority::First => actions.first().copied(),
            };
            if let Some(action) = selected {
                self.execute_action(action);
            }
            for n in 1..=7 {
                let key = match n {
                    1 => Key::Num1,
                    2 => Key::Num2,
                    3 => Key::Num3,
                    4 => Key::Num4,
                    5 => Key::Num5,
                    6 => Key::Num6,
                    _ => Key::Num7,
                };
                if input.key_pressed(key) && self.mode == Mode::PerfectClear {
                    self.pc_goal = n;
                    self.configure_pc_queue();
                }
            }
        });
    }

    pub(crate) fn handle_input_repeats(&mut self, ctx: &egui::Context) {
        if !self.play_mode || self.key_config_open || self.pending_key_binding.is_some() {
            self.left_repeat.held = false;
            self.right_repeat.held = false;
            self.soft_drop_repeat.held = false;
            return;
        }
        self.flush_buffered_action();

        let keys = self.settings.key_bindings.clone();
        let now = Instant::now();
        let (left_down, right_down, soft_down, horizontal_events) = ctx.input(|input| {
            let events = actions_from_input(input, &keys)
                .into_iter()
                .filter(|action| matches!(action, GameAction::MoveLeft | GameAction::MoveRight))
                .collect::<Vec<_>>();
            (
                keys.move_left.is_down(input),
                keys.move_right.is_down(input),
                keys.soft_drop.is_down(input),
                events,
            )
        });
        let (effective_left_down, effective_right_down) =
            self.effective_horizontal_down(left_down, right_down, &horizontal_events);

        if repeat_ready(
            &mut self.left_repeat,
            effective_left_down,
            now,
            frames_to_ms(self.settings.das_frames),
            frames_to_ms(self.settings.arr_frames).max(1),
        ) {
            if self.settings.arr_frames <= 0.0 {
                while self.active.is_some() && !self.stats.top_out {
                    let before = self.active.clone();
                    self.execute_action(GameAction::MoveLeft);
                    if self.active == before {
                        break;
                    }
                }
            } else {
                self.execute_action(GameAction::MoveLeft);
            }
        }
        if repeat_ready(
            &mut self.right_repeat,
            effective_right_down,
            now,
            frames_to_ms(self.settings.das_frames),
            frames_to_ms(self.settings.arr_frames).max(1),
        ) {
            if self.settings.arr_frames <= 0.0 {
                while self.active.is_some() && !self.stats.top_out {
                    let before = self.active.clone();
                    self.execute_action(GameAction::MoveRight);
                    if self.active == before {
                        break;
                    }
                }
            } else {
                self.execute_action(GameAction::MoveRight);
            }
        }
        if repeat_ready(
            &mut self.soft_drop_repeat,
            soft_down,
            now,
            0,
            sdf_repeat_ms(self.settings.sdf_multiplier, self.settings.sdf_infinite),
        ) {
            self.execute_action(GameAction::SoftDrop);
        }
        if left_down || right_down || soft_down {
            ctx.request_repaint_after(Duration::from_millis(4));
        }
    }

    pub(crate) fn effective_horizontal_down(
        &mut self,
        left_down: bool,
        right_down: bool,
        events: &[GameAction],
    ) -> (bool, bool) {
        match (left_down, right_down) {
            (true, true) => {
                let selected = match self.settings.simultaneous_input_priority {
                    SimultaneousInputPriority::Last => {
                        events.last().copied().or(self.horizontal_priority)
                    }
                    SimultaneousInputPriority::First => {
                        self.horizontal_priority.or_else(|| events.first().copied())
                    }
                }
                .unwrap_or(GameAction::MoveLeft);
                self.horizontal_priority = Some(selected);
                (
                    selected == GameAction::MoveLeft,
                    selected == GameAction::MoveRight,
                )
            }
            (true, false) => {
                self.horizontal_priority = Some(GameAction::MoveLeft);
                (true, false)
            }
            (false, true) => {
                self.horizontal_priority = Some(GameAction::MoveRight);
                (false, true)
            }
            (false, false) => {
                self.horizontal_priority = None;
                (false, false)
            }
        }
    }

    pub(crate) fn tick_gravity(&mut self, ctx: &egui::Context) {
        if !self.play_mode || self.stats.top_out {
            return;
        }
        if self.mode == Mode::Master {
            self.apply_20g_gravity();
            if self.should_master_lock() {
                self.push_history();
                self.lock_active();
            }
            ctx.request_repaint();
            ctx.request_repaint_after(Duration::from_millis(16));
            return;
        }
        self.update_lock_timer();
        if let Some(started) = self.lock_started_at
            && started.elapsed() >= Duration::from_millis(self.settings.lock_delay_ms)
        {
            self.push_history();
            self.lock_active();
            ctx.request_repaint();
        } else if self.lock_started_at.is_some() {
            ctx.request_repaint_after(Duration::from_millis(8));
        }
    }
}

fn repeat_ready(
    state: &mut RepeatState,
    down: bool,
    now: Instant,
    initial_delay_ms: u64,
    repeat_ms: u64,
) -> bool {
    if !down {
        state.held = false;
        return false;
    }
    if !state.held {
        state.held = true;
        state.next_at = now + Duration::from_millis(initial_delay_ms);
        return false;
    }
    if now >= state.next_at {
        state.next_at = now + Duration::from_millis(repeat_ms.max(1));
        return true;
    }
    false
}

pub(super) fn frames_to_ms(frames: f32) -> u64 {
    (frames.max(0.0) * 1000.0 / 60.0).round() as u64
}

fn sdf_repeat_ms(multiplier: f32, infinite: bool) -> u64 {
    if infinite {
        1
    } else {
        (1000.0 / (60.0 * multiplier.max(1.0))).round().max(1.0) as u64
    }
}

fn actions_from_input(input: &egui::InputState, keys: &KeyBindings) -> Vec<GameAction> {
    input
        .events
        .iter()
        .filter_map(|event| {
            let Event::Key {
                key, pressed: true, ..
            } = event
            else {
                return None;
            };
            let code = format!("{key:?}");
            if code == keys.move_left.code {
                Some(GameAction::MoveLeft)
            } else if code == keys.move_right.code {
                Some(GameAction::MoveRight)
            } else if code == keys.soft_drop.code {
                Some(GameAction::SoftDrop)
            } else if code == keys.hard_drop.code {
                Some(GameAction::HardDrop)
            } else if code == keys.rotate_cw.code {
                Some(GameAction::RotateCw)
            } else if code == keys.rotate_ccw.code {
                Some(GameAction::RotateCcw)
            } else if code == keys.rotate_180.code {
                Some(GameAction::Rotate180)
            } else if code == keys.hold.code {
                Some(GameAction::Hold)
            } else {
                None
            }
        })
        .collect()
}
