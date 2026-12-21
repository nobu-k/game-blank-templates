//! The logic of Checkers as small functions, in the order in which the
//! exercises in learn/checkers build them up. Each is the solution to one exercise.

use crate::model::{Board, Cell, Direction, EMPTY_BOARD, Move, Piece, PieceCounts, Player, SIZE, Square};

/// Whether cell is one of the dark squares, where the pieces stand. The
/// corner at the top left is light. Cells off the board are never dark.
pub fn is_dark_square(cell: Cell) -> bool {
    let size = SIZE as i32;
    let is_on_board = cell.col >= 0 && cell.col < size && cell.row >= 0 && cell.row < size;
    is_on_board && (cell.col + cell.row) % 2 == 1
}

/// The board a game starts with: blue pieces on the dark squares of the top
/// three rows, yellow ones on those of the bottom three, and no kings.
pub fn start_board() -> Board {
    let mut board = EMPTY_BOARD;
    for row in 0..SIZE as i32 {
        for col in 0..SIZE as i32 {
            let cell = Cell { col, row };
            if is_dark_square(cell) && row < 3 {
                board[row as usize][col as usize] = Some(Piece { player: Player::Blue, is_king: false });
            } else if is_dark_square(cell) && row >= SIZE as i32 - 3 {
                board[row as usize][col as usize] = Some(Piece { player: Player::Yellow, is_king: false });
            } else {
                board[row as usize][col as usize] = None;
            }
        }
    }
    board
}

/// The piece at cell, or None if its square is empty or off the board.
pub fn piece_at(board: &Board, cell: Cell) -> Square {
    let size = SIZE as i32;
    if cell.row < 0 || cell.row >= size || cell.col < 0 || cell.col >= size {
        return None;
    }
    board[cell.row as usize][cell.col as usize]
}

/// The diagonal directions a piece may move in: forward for a plain piece,
/// which is up for yellow and down for blue, and all four ways for a king.
pub fn forward_directions(piece: Piece) -> Vec<Direction> {
    let up = vec![Direction { col: -1, row: -1 }, Direction { col: 1, row: -1 }];
    let down = vec![Direction { col: -1, row: 1 }, Direction { col: 1, row: 1 }];
    if piece.is_king {
        return [up, down].concat();
    }
    if piece.player == Player::Yellow { up } else { down }
}

/// The moves of the piece at cell without a jump: one step onto an empty square.
pub fn simple_moves(board: &Board, cell: Cell) -> Vec<Move> {
    let Some(piece) = piece_at(board, cell) else { return Vec::new() };
    let mut moves = Vec::new();
    for direction in forward_directions(piece) {
        let to = Cell { col: cell.col + direction.col, row: cell.row + direction.row };
        if is_dark_square(to) && piece_at(board, to).is_none() {
            moves.push(Move { from: cell, to, captured: None });
        }
    }
    moves
}

/// The jumps for the piece at cell: over a piece of the other player right
/// next to it, onto the empty square just beyond.
pub fn jumps_from(board: &Board, cell: Cell) -> Vec<Move> {
    let Some(piece) = piece_at(board, cell) else { return Vec::new() };
    let mut jumps = Vec::new();
    for direction in forward_directions(piece) {
        let over = Cell { col: cell.col + direction.col, row: cell.row + direction.row };
        let to = Cell { col: cell.col + 2 * direction.col, row: cell.row + 2 * direction.row };
        let is_other = piece_at(board, over).is_some_and(|jumped| jumped.player != piece.player);
        if is_other && is_dark_square(to) && piece_at(board, to).is_none() {
            jumps.push(Move { from: cell, to, captured: Some(over) });
        }
    }
    jumps
}

/// The board after mv: the piece moves, the piece it jumps over comes off,
/// and a piece that reaches the far row becomes a king. It owns board, its
/// own copy, and changes that.
pub fn apply_move(board: Board, mv: Move) -> Board {
    let mut board = board;
    let mut piece = board[mv.from.row as usize][mv.from.col as usize];
    board[mv.from.row as usize][mv.from.col as usize] = None;
    if let Some(captured) = mv.captured {
        board[captured.row as usize][captured.col as usize] = None;
    }
    if let Some(moved) = piece {
        let far_row = if moved.player == Player::Yellow { 0 } else { SIZE as i32 - 1 };
        if mv.to.row == far_row {
            piece = Some(Piece { player: moved.player, is_king: true });
        }
    }
    board[mv.to.row as usize][mv.to.col as usize] = piece;
    board
}

/// Every move player may make, row by row from the top left. Jumping is a
/// must: if any piece can jump, only the jumps are allowed.
pub fn legal_moves(board: &Board, player: Player) -> Vec<Move> {
    let mut moves = Vec::new();
    let mut jumps = Vec::new();
    for row in 0..SIZE as i32 {
        for col in 0..SIZE as i32 {
            let cell = Cell { col, row };
            if piece_at(board, cell).is_some_and(|piece| piece.player == player) {
                moves.extend(simple_moves(board, cell));
                jumps.extend(jumps_from(board, cell));
            }
        }
    }
    if jumps.is_empty() { moves } else { jumps }
}

/// Who has won when it's player's turn: the other player if player can't
/// move, which includes having no pieces left, or else nobody yet.
pub fn winner(board: &Board, player: Player) -> Option<Player> {
    if !legal_moves(board, player).is_empty() {
        return None;
    }
    Some(if player == Player::Yellow { Player::Blue } else { Player::Yellow })
}

/// How many pieces each player has on the board, kings included.
pub fn count_pieces(board: &Board) -> PieceCounts {
    let mut counts = PieceCounts { yellow: 0, blue: 0 };
    for row in board {
        for square in row {
            match square {
                Some(Piece { player: Player::Yellow, .. }) => counts.yellow += 1,
                Some(Piece { player: Player::Blue, .. }) => counts.blue += 1,
                None => {}
            }
        }
    }
    counts
}

/// The move the computer plays on Medium, or None if player can't move. It
/// looks one move ahead: after each of its moves, it expects the other player
/// to answer with the move that leaves player the fewest pieces compared with
/// theirs. Of the moves where that is best for player, it picks one with
/// random, from 0 up to, but not including, 1.
pub fn choose_move(board: &Board, player: Player, random: f64) -> Option<Move> {
    let other = if player == Player::Yellow { Player::Blue } else { Player::Yellow };
    let mut best = Vec::new();
    let mut best_score = i32::MIN;
    for mv in legal_moves(board, player) {
        let after = apply_move(*board, mv);
        let mut score = i32::MAX;
        for reply in legal_moves(&after, other) {
            let counts = count_pieces(&apply_move(after, reply));
            score = score.min(counts.of(player) as i32 - counts.of(other) as i32);
        }
        if score > best_score {
            best.clear();
        }
        if score >= best_score {
            best.push(mv);
            best_score = score;
        }
    }
    best.get((random * best.len() as f64) as usize).copied()
}
