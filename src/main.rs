#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn opposite(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceKind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

fn main() {
    let board = Board::empty();

    println!("Board: {board:?}");

    let own_pieces = board.occupancy[board.side_to_move as usize];
    let opponent = board.occupancy[board.side_to_move.opposite() as usize];

    println!("Side to move: {:?}", board.side_to_move);
    println!("Own pieces: {own_pieces}, opponent: {opponent}");
}