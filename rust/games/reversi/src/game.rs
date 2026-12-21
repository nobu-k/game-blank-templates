//! The logic of Reversi as small functions, in the order in which the
//! exercises in learn/reversi build them up. Each is the solution to one exercise.

use crate::model::{Board, Cell, DIRECTIONS, Direction, DiscCounts, Player, SIZE};

/// The disc at cell, or None if its square is empty or off the board.
pub fn piece_at(board: &Board, cell: Cell) -> Option<Player> {
    let size = SIZE as i32;
    if cell.col < 0 || cell.row < 0 || cell.col >= size || cell.row >= size {
        return None;
    }
    board[cell.row as usize][cell.col as usize]
}

/// The cell one step from cell in direction, on the board or not.
pub fn next_cell(cell: Cell, direction: Direction) -> Cell {
    Cell { col: cell.col + direction.col, row: cell.row + direction.row }
}

/// The board with a disc of player on every one of cells. It owns the board
/// it gets (a copy), so it may change it and give it back.
pub fn place_discs(board: Board, cells: &[Cell], player: Player) -> Board {
    let mut board = board;
    for cell in cells {
        board[cell.row as usize][cell.col as usize] = Some(player);
    }
    board
}

/// The discs that a disc of player on cell would flip in one direction: a
/// line of the other player's discs that ends in one of player's own.
pub fn flips_in_direction(board: &Board, cell: Cell, direction: Direction, player: Player) -> Vec<Cell> {
    let mut line = Vec::new();
    let mut current = cell;
    for _ in 1..SIZE {
        current = next_cell(current, direction);
        match piece_at(board, current) {
            None => return Vec::new(),
            Some(piece) if piece == player => return line,
            Some(_) => line.push(current),
        }
    }
    Vec::new()
}

/// Every disc that a disc of player on cell would flip.
pub fn flips_for(board: &Board, cell: Cell, player: Player) -> Vec<Cell> {
    let mut flips = Vec::new();
    for direction in DIRECTIONS {
        flips.extend(flips_in_direction(board, cell, direction, player));
    }
    flips
}

/// The empty cells where player flips something, row by row.
pub fn legal_moves(board: &Board, player: Player) -> Vec<Cell> {
    let mut moves = Vec::new();
    for row in 0..SIZE as i32 {
        for col in 0..SIZE as i32 {
            let cell = Cell { col, row };
            if piece_at(board, cell).is_none() && !flips_for(board, cell, player).is_empty() {
                moves.push(cell);
            }
        }
    }
    moves
}

/// How many discs each player has on the board.
pub fn count_discs(board: &Board) -> DiscCounts {
    let mut counts = DiscCounts { yellow: 0, purple: 0 };
    for row in board {
        for square in row {
            match square {
                Some(Player::Yellow) => counts.yellow += 1,
                Some(Player::Purple) => counts.purple += 1,
                None => {}
            }
        }
    }
    counts
}

/// Whose turn it is after player has moved: the other player's if they can
/// move, else player's again, or None when neither can: the game is over.
pub fn next_player(board: &Board, player: Player) -> Option<Player> {
    let other = if player == Player::Yellow { Player::Purple } else { Player::Yellow };
    if !legal_moves(board, other).is_empty() {
        return Some(other);
    }
    if !legal_moves(board, player).is_empty() {
        return Some(player);
    }
    None
}

/// The first of the moves that flip the most discs, or None if there's none.
pub fn most_flips(board: &Board, player: Player) -> Option<Cell> {
    let mut best = None;
    let mut best_count = 0;
    for cell in legal_moves(board, player) {
        let count = flips_for(board, cell, player).len();
        if count > best_count {
            best = Some(cell);
            best_count = count;
        }
    }
    best
}

/// How good a square is to have: corners are the best, the squares next to
/// them the worst, and the rest of the edge is better than the middle.
pub fn square_value(cell: Cell) -> i32 {
    let last = SIZE as i32 - 1;
    let is_edge = |index: i32| index == 0 || index == last;
    let is_near_edge = |index: i32| index <= 1 || index >= last - 1;
    if is_edge(cell.col) && is_edge(cell.row) {
        10
    } else if is_near_edge(cell.col) && is_near_edge(cell.row) {
        -2
    } else if is_edge(cell.col) || is_edge(cell.row) {
        1
    } else {
        0
    }
}
