use checkmate::board::Board;

fn main() {
    let board = Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");

    println!("Board: {board:?}");

    let own_pieces = board.occupancy[board.side_to_move as usize];
    let opponent = board.occupancy[board.side_to_move.opposite() as usize];

    println!("Side to move: {:?}", board.side_to_move);
    println!("Own pieces: {own_pieces}, opponent: {opponent}");

    use checkmate::types::{Move, MoveFlag, PieceKind};

    let m = Move::new(12, 28, MoveFlag::DoublePush, None);
    println!("{}", m.to_uci()); // e2e4

    let p = Move::new(52, 60, MoveFlag::Normal, Some(PieceKind::Queen));
    println!("{}", p.to_uci()); // e7e8q
}