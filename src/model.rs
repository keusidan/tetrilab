pub(crate) const MAX_HISTORY: usize = 100;
pub(crate) const STANDARD_W: usize = 10;
pub(crate) const STANDARD_H: usize = 20;
pub(crate) const BOARD_MAX: usize = 32;
pub(crate) const QUEUE_VISIBLE: usize = 5;

mod settings;
mod types;

pub(crate) use settings::*;
pub(crate) use types::*;

pub(crate) const PIECES: [Piece; 7] = [
    Piece::I,
    Piece::J,
    Piece::L,
    Piece::O,
    Piece::S,
    Piece::T,
    Piece::Z,
];
