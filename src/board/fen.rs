use super::Board;
use crate::types::{Color, PieceKind};

impl Board {
    pub fn from_fen(fen: &str) -> Board {
        let mut board = Board::empty();
        let mut parts = fen.split_whitespace();

        let placement = parts.next().unwrap();
        let mut rank: i32 = 7;
        let mut file: i32 = 0;

        for c in placement.chars() {
            if c == '/' {
                rank -= 1;
                file = 0;
            } else if c.is_ascii_digit() {
                file += c.to_digit(10).unwrap() as i32;
            } else {
                let sq = (rank * 8 + file) as u32;

                let color = if c.is_ascii_uppercase() { Color::White } else { Color::Black };

                let kind = match c.to_ascii_lowercase() {
                    'p' => PieceKind::Pawn,
                    'n' => PieceKind::Knight,
                    'b' => PieceKind::Bishop,
                    'r' => PieceKind::Rook,
                    'q' => PieceKind::Queen,
                    'k' => PieceKind::King,
                    _ => panic!("Invalid FEN character: {c}"),
                };

                board.pieces[color as usize][kind as usize] |= 1u64 << sq;
                file += 1;
            }
        }

        board.side_to_move = match parts.next().unwrap() {
            "w" => Color::White,
            "b" => Color::Black,
            s => panic!("Invalid side to move: {s}"),
        };

        for c in parts.next().unwrap().chars() {
            match c {
                'K' => board.castling |= 1,
                'Q' => board.castling |= 2,
                'k' => board.castling |= 4,
                'q' => board.castling |= 8,
                '-' => {}
                _ => panic!("Invalid castling character: {c}"),
            }
        }

        let ep = parts.next().unwrap();
        board.en_passant = if ep == "-" {
            None
        } else {
            let bytes = ep.as_bytes();
            let file = bytes[0] - b'a';
            let rank = bytes[1] - b'1';
            Some(rank * 8 + file)
        };

        board.halfmove = parts.next().unwrap_or("0").parse().unwrap();
        board.fullmove = parts.next().unwrap_or("1").parse().unwrap();

        for color in 0..2 {
            board.occupancy[color] = board.pieces[color].iter().fold(0, |acc, &bb| acc | bb);
        }

        board
    }
}
