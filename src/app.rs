use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use arboard::Clipboard;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use eframe::egui::{
    self, Color32, Event, FontData, FontDefinitions, FontFamily, Key, Modifiers, Painter,
    PointerButton, Rect, Sense, Stroke, Ui, pos2, vec2,
};
use flate2::{Compression, read::ZlibDecoder, write::ZlibEncoder};
use rand::prelude::*;

use crate::assets::AssetManager;
use crate::model::*;
use crate::render::{classify_shape, draw_mino, image_to_board_cells};

const SETTINGS_PATH: &str = "tetrilab_settings.json";

use io::{configure_fonts, load_settings};

mod editor;
mod export;
mod game;
mod input;
mod io;
mod solver;
mod state;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeyBindingTarget {
    MoveLeft,
    MoveRight,
    SoftDrop,
    HardDrop,
    RotateCw,
    RotateCcw,
    Rotate180,
    Hold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameAction {
    MoveLeft,
    MoveRight,
    SoftDrop,
    HardDrop,
    RotateCw,
    RotateCcw,
    Rotate180,
    Hold,
}

#[derive(Clone, Copy)]
pub(crate) struct RepeatState {
    pub(crate) held: bool,
    pub(crate) next_at: Instant,
}

#[derive(Clone)]
pub(crate) struct SolverTaskResult {
    pub(crate) text: String,
    pub(crate) status: String,
    pub(crate) solution: Vec<(usize, usize, Piece)>,
    pub(crate) result_files: Vec<String>,
    pub(crate) result_patterns: Vec<String>,
    pub(crate) cache_key: Option<String>,
    pub(crate) cache_entry: Option<SolverCacheEntry>,
}

#[derive(Clone)]
pub(crate) struct SolverCacheEntry {
    pub(crate) text: String,
    pub(crate) found: bool,
    pub(crate) solution: Vec<(usize, usize, Piece)>,
    pub(crate) result_files: Vec<String>,
    pub(crate) result_patterns: Vec<String>,
}

pub(crate) struct SolverPauseState {
    pub(crate) play_mode: bool,
    pub(crate) active: Option<ActivePiece>,
    pub(crate) can_hold: bool,
    pub(crate) play_started_at: Option<Instant>,
    pub(crate) stopped_play_secs: Option<f32>,
    pub(crate) lock_started_at: Option<Instant>,
}

impl RepeatState {
    fn new() -> Self {
        Self {
            held: false,
            next_at: Instant::now(),
        }
    }
}

pub(crate) struct TetriLab {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) board: Vec<Cell>,
    pub(crate) queue: VecDeque<Piece>,
    pub(crate) hold: Option<Piece>,
    pub(crate) active: Option<ActivePiece>,
    pub(crate) can_hold: bool,
    pub(crate) stats: Stats,
    pub(crate) settings: Settings,
    pub(crate) assets: AssetManager,
    pub(crate) mode: Mode,
    pub(crate) bag_mode: BagMode,
    pub(crate) fixed_list: String,
    pub(crate) fixed_index: usize,
    pub(crate) seed: u64,
    pub(crate) rng: StdRng,
    pub(crate) history: Vec<Snapshot>,
    pub(crate) future: Vec<Snapshot>,
    pub(crate) piece_history: Vec<Snapshot>,
    pub(crate) piece_future: Vec<Snapshot>,
    pub(crate) selected_cell: Cell,
    pub(crate) highlight_mode: bool,
    pub(crate) queue_text: String,
    pub(crate) hold_text: String,
    pub(crate) fumen_text: String,
    pub(crate) state_text: String,
    pub(crate) solver_text: String,
    pub(crate) solver_log_open: bool,
    pub(crate) solver_patterns_open: bool,
    pub(crate) solver_pattern_view_open: bool,
    pub(crate) solver_pattern_view_index: Option<usize>,
    pub(crate) solver_pattern_view_step: usize,
    pub(crate) solver_solution: Vec<(usize, usize, Piece)>,
    pub(crate) solver_result_files: Vec<String>,
    pub(crate) solver_result_patterns: Vec<String>,
    pub(crate) solver_target_lines: usize,
    pub(crate) solver_receiver: Option<Receiver<SolverTaskResult>>,
    pub(crate) solver_pause: Option<SolverPauseState>,
    pub(crate) solver_cache: HashMap<String, SolverCacheEntry>,
    pub(crate) pc_goal: usize,
    pub(crate) pc_bag_left: usize,
    pub(crate) status: String,
    pub(crate) play_mode: bool,
    pub(crate) key_config_open: bool,
    pub(crate) pending_key_binding: Option<KeyBindingTarget>,
    pub(crate) input_count: u64,
    pub(crate) play_started_at: Option<Instant>,
    pub(crate) stopped_play_secs: Option<f32>,
    pub(crate) left_repeat: RepeatState,
    pub(crate) right_repeat: RepeatState,
    pub(crate) soft_drop_repeat: RepeatState,
    pub(crate) lock_started_at: Option<Instant>,
    pub(crate) edit_stroke_active: bool,
    pub(crate) comp_stroke: Vec<(usize, usize, Cell)>,
    pub(crate) comp_stroke_done: bool,
    pub(crate) comp_transformed_cells: Vec<(usize, usize, Cell)>,
    pub(crate) buffered_action: Option<(GameAction, Instant)>,
    pub(crate) horizontal_priority: Option<GameAction>,
    pub(crate) cheese_hole: usize,
    pub(crate) master_last_action_at: Option<Instant>,
    pub(crate) master_rotation_count: u8,
}

impl TetriLab {
    pub(crate) fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_fonts(&cc.egui_ctx);
        let seed = rand::thread_rng().r#gen();
        let settings = load_settings();
        let assets = AssetManager::new(&cc.egui_ctx, &settings.skin_id, &settings.sfx_id);
        let mut app = Self {
            width: STANDARD_W,
            height: STANDARD_H,
            board: vec![Cell::Empty; STANDARD_W * STANDARD_H],
            queue: VecDeque::new(),
            hold: None,
            active: None,
            can_hold: true,
            stats: Stats::default(),
            settings,
            assets,
            mode: Mode::Training,
            bag_mode: BagMode::SevenBag,
            fixed_list: "IJLOSTZ".to_owned(),
            fixed_index: 0,
            seed,
            rng: StdRng::seed_from_u64(seed),
            history: Vec::new(),
            future: Vec::new(),
            piece_history: Vec::new(),
            piece_future: Vec::new(),
            selected_cell: Cell::Piece(Piece::T),
            highlight_mode: false,
            queue_text: String::new(),
            hold_text: String::new(),
            fumen_text: String::new(),
            state_text: String::new(),
            solver_text: String::new(),
            solver_log_open: false,
            solver_patterns_open: false,
            solver_pattern_view_open: false,
            solver_pattern_view_index: None,
            solver_pattern_view_step: 0,
            solver_solution: Vec::new(),
            solver_result_files: Vec::new(),
            solver_result_patterns: Vec::new(),
            solver_target_lines: 4,
            solver_receiver: None,
            solver_pause: None,
            solver_cache: HashMap::new(),
            pc_goal: 1,
            pc_bag_left: 7,
            status: "Ready".to_owned(),
            play_mode: false,
            key_config_open: false,
            pending_key_binding: None,
            input_count: 0,
            play_started_at: None,
            stopped_play_secs: None,
            left_repeat: RepeatState::new(),
            right_repeat: RepeatState::new(),
            soft_drop_repeat: RepeatState::new(),
            lock_started_at: None,
            edit_stroke_active: false,
            comp_stroke: Vec::new(),
            comp_stroke_done: false,
            comp_transformed_cells: Vec::new(),
            buffered_action: None,
            horizontal_priority: None,
            cheese_hole: 0,
            master_last_action_at: None,
            master_rotation_count: 0,
        };
        app.refill_queue();
        app.sync_text_fields();
        app
    }

    pub(crate) fn start_play(&mut self) {
        if self.solver_is_running() {
            return;
        }
        self.play_mode = true;
        self.reset_play_stats();
        self.active = None;
        self.piece_history.clear();
        self.piece_future.clear();
        self.spawn_next();
        self.status = "Play mode".to_owned();
    }

    pub(crate) fn stop_play(&mut self) {
        if self.solver_is_running() {
            return;
        }
        self.play_mode = false;
        self.active = None;
        self.can_hold = true;
        self.master_last_action_at = None;
        self.master_rotation_count = 0;
        self.stop_play_timer();
        self.status = "Edit mode".to_owned();
    }
}

impl Drop for TetriLab {
    fn drop(&mut self) {
        self.save_settings();
    }
}
