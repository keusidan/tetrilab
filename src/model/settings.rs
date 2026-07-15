use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use super::*;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    pub(crate) language: Language,
    pub(crate) key_bindings: KeyBindings,
    pub(crate) rotation_system: RotationSystem,
    pub(crate) solver_scope: SolverScope,
    pub(crate) simultaneous_input_priority: SimultaneousInputPriority,
    pub(crate) input_buffer_ms: u64,
    pub(crate) das_frames: f32,
    pub(crate) arr_frames: f32,
    pub(crate) dcd_frames: f32,
    pub(crate) sdf_multiplier: f32,
    pub(crate) sdf_infinite: bool,
    pub(crate) lock_delay_ms: u64,
    pub(crate) das_cancel: bool,
    pub(crate) infinite_hold: bool,
    pub(crate) auto_shuffle_on_paste: bool,
    pub(crate) clear_highlights_with_lines: bool,
    pub(crate) mirror_queue_hold: bool,
    pub(crate) ghost_piece: bool,
    pub(crate) comp_enabled: bool,
    pub(crate) cheese_auto_enabled: bool,
    pub(crate) cheese_hole_change_percent: f32,
    pub(crate) cheese_rise_rows: usize,
    pub(crate) cheese_rise_trigger: CheeseRiseTrigger,
    pub(crate) cheese_hole_mode: CheeseHoleMode,
    pub(crate) cheese_fixed_hole: usize,
    pub(crate) cheese_hole_columns: Vec<bool>,
    pub(crate) center_scale: f32,
    pub(crate) left_panel_open: bool,
    pub(crate) right_panel_open: bool,
    pub(crate) volume: f32,
    pub(crate) skin_id: String,
    pub(crate) sfx_id: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::English,
            key_bindings: KeyBindings::default(),
            rotation_system: RotationSystem::Srs,
            solver_scope: SolverScope::CurrentNext,
            simultaneous_input_priority: SimultaneousInputPriority::Last,
            input_buffer_ms: 120,
            das_frames: 6.5,
            arr_frames: 0.0,
            dcd_frames: 0.0,
            sdf_multiplier: 41.0,
            sdf_infinite: true,
            lock_delay_ms: 500,
            das_cancel: true,
            infinite_hold: false,
            auto_shuffle_on_paste: false,
            clear_highlights_with_lines: true,
            mirror_queue_hold: true,
            ghost_piece: true,
            comp_enabled: true,
            cheese_auto_enabled: false,
            cheese_hole_change_percent: 30.0,
            cheese_rise_rows: 6,
            cheese_rise_trigger: CheeseRiseTrigger::ComboBreak,
            cheese_hole_mode: CheeseHoleMode::Random,
            cheese_fixed_hole: 0,
            cheese_hole_columns: vec![true; STANDARD_W],
            center_scale: 1.0,
            left_panel_open: true,
            right_panel_open: true,
            volume: 0.6,
            skin_id: "default".to_owned(),
            sfx_id: "default".to_owned(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Snapshot {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) board: Vec<Cell>,
    pub(crate) queue: VecDeque<Piece>,
    pub(crate) hold: Option<Piece>,
    pub(crate) active: Option<ActivePiece>,
    pub(crate) stats: Stats,
    pub(crate) bag_mode: BagMode,
    pub(crate) fixed_list: String,
    pub(crate) seed: u64,
    pub(crate) mode: Mode,
    pub(crate) pc_goal: usize,
    pub(crate) pc_bag_left: usize,
    pub(crate) input_count: u64,
}
