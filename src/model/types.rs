use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) enum Piece {
    I,
    J,
    L,
    O,
    S,
    T,
    Z,
}

impl Piece {
    pub(crate) fn from_char(c: char) -> Option<Self> {
        match c.to_ascii_uppercase() {
            'I' => Some(Self::I),
            'J' => Some(Self::J),
            'L' => Some(Self::L),
            'O' => Some(Self::O),
            'S' => Some(Self::S),
            'T' => Some(Self::T),
            'Z' => Some(Self::Z),
            _ => None,
        }
    }

    pub(crate) fn as_char(self) -> char {
        match self {
            Self::I => 'I',
            Self::J => 'J',
            Self::L => 'L',
            Self::O => 'O',
            Self::S => 'S',
            Self::T => 'T',
            Self::Z => 'Z',
        }
    }

    pub(crate) fn mirrored(self) -> Self {
        match self {
            Self::J => Self::L,
            Self::L => Self::J,
            Self::S => Self::Z,
            Self::Z => Self::S,
            p => p,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Cell {
    Empty,
    Garbage,
    Highlight,
    Piece(Piece),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Mode {
    Training,
    Cheese,
    FourWide,
    Master,
    PerfectClear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum BagMode {
    SevenBag,
    FourteenBag,
    Random,
    FixedList,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum RotationSystem {
    Srs,
    SrsPlusTetrio,
    AllSpinTetrio,
    Simple,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum SimultaneousInputPriority {
    Last,
    First,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum SolverScope {
    CurrentNext,
    AllSevenBag,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum CheeseRiseTrigger {
    ComboBreak,
    LineClear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum CheeseHoleMode {
    Random,
    Fixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Language {
    English,
    Japanese,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BindKey {
    pub(crate) code: String,
}

impl BindKey {
    pub(crate) fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }

    pub(crate) fn from_egui_key(key: eframe::egui::Key) -> Self {
        Self::new(format!("{key:?}"))
    }

    pub(crate) fn is_down(&self, input: &eframe::egui::InputState) -> bool {
        input
            .keys_down
            .iter()
            .any(|key| format!("{key:?}") == self.code)
    }

    pub(crate) fn label(&self) -> &str {
        match self.code.as_str() {
            "ArrowLeft" => "Left",
            "ArrowRight" => "Right",
            "ArrowDown" => "Down",
            "ArrowUp" => "Up",
            "Space" => "Space",
            code => code,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct KeyBindings {
    pub(crate) move_left: BindKey,
    pub(crate) move_right: BindKey,
    pub(crate) soft_drop: BindKey,
    pub(crate) hard_drop: BindKey,
    pub(crate) rotate_cw: BindKey,
    pub(crate) rotate_ccw: BindKey,
    pub(crate) rotate_180: BindKey,
    pub(crate) hold: BindKey,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            move_left: BindKey::new("ArrowLeft"),
            move_right: BindKey::new("ArrowRight"),
            soft_drop: BindKey::new("ArrowDown"),
            hard_drop: BindKey::new("Space"),
            rotate_cw: BindKey::new("ArrowUp"),
            rotate_ccw: BindKey::new("Z"),
            rotate_180: BindKey::new("A"),
            hold: BindKey::new("C"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) enum Rotation {
    North,
    East,
    South,
    West,
}

impl Rotation {
    pub(crate) fn cw(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }

    pub(crate) fn ccw(self) -> Self {
        match self {
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
            Self::East => Self::North,
        }
    }

    pub(crate) fn flip(self) -> Self {
        match self {
            Self::North => Self::North,
            Self::East => Self::West,
            Self::South => Self::South,
            Self::West => Self::East,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct ActivePiece {
    pub(crate) piece: Piece,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) rot: Rotation,
    pub(crate) last_rotate: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Stats {
    pub(crate) lines: u32,
    pub(crate) attack: u32,
    pub(crate) pieces: u32,
    pub(crate) combo: i32,
    pub(crate) b2b: bool,
    pub(crate) last_attack: String,
    pub(crate) perfect_clear: bool,
    pub(crate) top_out: bool,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            lines: 0,
            attack: 0,
            pieces: 0,
            combo: -1,
            b2b: false,
            last_attack: String::new(),
            perfect_clear: false,
            top_out: false,
        }
    }
}
