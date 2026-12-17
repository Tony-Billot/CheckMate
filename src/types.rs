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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceKind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: u8,
    pub to: u8,
    pub flag: MoveFlag,
    pub promotion: Option<PieceKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveFlag {
    Normal,
    DoublePush,
    EnPassant,
    Castle,
}

impl Move {
    pub fn new(from: u8, to: u8, flag: MoveFlag, promotion: Option<PieceKind>) -> Move {
        Move {
            from,
            to,
            flag,
            promotion,
        }
    }

    pub fn to_uci(&self) -> String {
        let from_file = (self.from % 8) as u8 + b'a';
        let from_rank = (self.from / 8) as u8 + b'1';
        let to_file = (self.to % 8) as u8 + b'a';
        let to_rank = (self.to / 8) as u8 + b'1';

        let mut uci = String::new();
        uci.push(from_file as char);
        uci.push(from_rank as char);
        uci.push(to_file as char);
        uci.push(to_rank as char);

        if let Some(promotion) = self.promotion {
            let promotion_char = match promotion {
                PieceKind::Knight => 'n',
                PieceKind::Bishop => 'b',
                PieceKind::Rook => 'r',
                PieceKind::Queen => 'q',
                _ => panic!("Invalid promotion piece"),
            };
            uci.push(promotion_char);
        }

        uci
    }
}