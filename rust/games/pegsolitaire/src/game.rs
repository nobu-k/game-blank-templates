//! The logic of Peg Solitaire as small functions, in the order in which the
//! exercises in learn/pegsolitaire build them up. Each is the solution to one exercise.

use crate::model::{Board, Cell, SIZE};

/// Whether cell is one of the 33 holes of the cross-shaped board.
pub fn is_on_board(cell: Cell) -> bool {
    let Cell { col, row } = cell;
    let is_in_square = (0..SIZE).contains(&col) && (0..SIZE).contains(&row);
    let is_in_middle_columns = (2..=4).contains(&col);
    let is_in_middle_rows = (2..=4).contains(&row);
    is_in_square && (is_in_middle_columns || is_in_middle_rows)
}

/// Whether there is a peg at cell. Cells off the board have none.
pub fn peg_at(board: &Board, cell: Cell) -> bool {
    if cell.col < 0 || cell.row < 0 {
        return false;
    }
    board.get(cell.row as usize).and_then(|pegs| pegs.get(cell.col as usize)) == Some(&true)
}

/// The cell halfway between two others.
pub fn middle_of(from: Cell, to: Cell) -> Cell {
    Cell { col: (from.col + to.col) / 2, row: (from.row + to.row) / 2 }
}

/// Whether the peg at from can jump to to: two holes away in a straight
/// line, over a peg, into an empty hole.
pub fn can_jump(board: &Board, from: Cell, to: Cell) -> bool {
    let cols = (to.col - from.col).abs();
    let rows = (to.row - from.row).abs();
    let is_two_in_line = (cols == 2 && rows == 0) || (cols == 0 && rows == 2);
    if !is_two_in_line {
        return false;
    }
    peg_at(board, from) && is_on_board(to) && !peg_at(board, to) && peg_at(board, middle_of(from, to))
}

/// The board after the peg at from jumps over another one to to. It owns the
/// board, and may change it.
pub fn jump(board: Board, from: Cell, to: Cell) -> Board {
    let mut next = board;
    next[from.row as usize][from.col as usize] = false;
    next[to.row as usize][to.col as usize] = true;
    let middle = middle_of(from, to);
    next[middle.row as usize][middle.col as usize] = false;
    next
}

/// The holes the peg at cell can jump to.
pub fn jumps_from(board: &Board, cell: Cell) -> Vec<Cell> {
    let Cell { col, row } = cell;
    let landings = [Cell { col: col - 2, row }, Cell { col: col + 2, row }, Cell { col, row: row - 2 }, Cell { col, row: row + 2 }];
    landings.into_iter().filter(|to| can_jump(board, cell, *to)).collect()
}

/// How many pegs are on the board.
pub fn pegs_left(board: &Board) -> usize {
    board.iter().map(|pegs| pegs.iter().filter(|peg| **peg).count()).sum()
}

/// Whether any peg on the board can still jump.
pub fn any_jump_left(board: &Board) -> bool {
    for row in 0..board.len() {
        for col in 0..board[row].len() {
            if !jumps_from(board, Cell { col: col as i32, row: row as i32 }).is_empty() {
                return true;
            }
        }
    }
    false
}

/// A word or two about how well a game went.
pub fn rating_for(pegs: usize, peg_in_center: bool) -> &'static str {
    if pegs == 1 && peg_in_center {
        return "Perfect!";
    }
    if pegs == 1 {
        return "Excellent";
    }
    if pegs == 2 {
        return "Very good";
    }
    if pegs <= 4 {
        return "Good";
    }
    "Keep trying"
}

/// The boards without the last one, but never without the first. It owns the
/// history, and may change it.
pub fn undo(history: Vec<Board>) -> Vec<Board> {
    let mut history = history;
    if history.len() > 1 {
        history.pop();
    }
    history
}
