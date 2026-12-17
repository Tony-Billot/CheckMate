mod fen;

use crate::types::Color;

#[derive(Debug, Clone, Copy)]
pub struct Board {
    pub pieces: [[u64; 6]; 2],
    pub occupancy: [u64; 2],
    pub side_to_move: Color,
    pub castling: u8,
    pub en_passant: Option<u8>,
    pub halfmove: u32,
    pub fullmove: u32,
}

impl Board {
    pub fn empty() -> Board {
        Board {
            pieces: [[0; 6]; 2],
            occupancy: [0; 2],
            side_to_move: Color::White,
            castling: 0,
            en_passant: None,
            halfmove: 0,
            fullmove: 1,
        }
    }
}
