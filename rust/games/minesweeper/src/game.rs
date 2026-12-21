//! The logic of Minesweeper as small functions, in the order in which the
//! exercises in learn/minesweeper build them up. Each is the solution to one exercise.

use crate::model::{Board, Cell};

/// The board with the square at cell revealed, unless it has a flag.
/// The board is yours to change and give back.
pub fn reveal(board: Board, cell: Cell) -> Board {
    let mut board = board;
    let square = &mut board[cell.row][cell.col];
    if !square.is_flagged {
        square.is_revealed = true;
    }
    board
}

/// The up to eight cells around cell on a board of size × size squares.
pub fn neighbors_of(cell: Cell, size: usize) -> Vec<Cell> {
    let mut neighbors = Vec::new();
    for row in cell.row.saturating_sub(1)..=(cell.row + 1).min(size - 1) {
        for col in cell.col.saturating_sub(1)..=(cell.col + 1).min(size - 1) {
            if col != cell.col || row != cell.row {
                neighbors.push(Cell { col, row });
            }
        }
    }
    neighbors
}

/// count different cells at random, none of them on or next to safe_cell.
/// Each call of random gives a number from 0 up to, but not including, 1.
pub fn place_mines(size: usize, count: usize, safe_cell: Cell, random: &mut dyn FnMut() -> f64) -> Vec<Cell> {
    let mut free = Vec::new();
    for row in 0..size {
        for col in 0..size {
            let is_near_safe_cell = col.abs_diff(safe_cell.col) <= 1 && row.abs_diff(safe_cell.row) <= 1;
            if !is_near_safe_cell {
                free.push(Cell { col, row });
            }
        }
    }
    let mut mines = Vec::new();
    while mines.len() < count && !free.is_empty() {
        let index = (random() * free.len() as f64) as usize;
        mines.push(free.remove(index));
    }
    mines
}

/// How many of the squares around cell have a mine.
pub fn count_mines_around(board: &Board, cell: Cell) -> usize {
    neighbors_of(cell, board.len()).iter().filter(|neighbor| board[neighbor.row][neighbor.col].is_mine).count()
}

/// Reveals the square at cell. If no mines touch it, reveals its neighbors
/// the same way, so a whole area without mines opens at once.
pub fn reveal_area(board: Board, cell: Cell) -> Board {
    let square = board[cell.row][cell.col];
    if square.is_revealed || square.is_flagged {
        return board;
    }
    let mut next = reveal(board, cell);
    if square.is_mine || count_mines_around(&next, cell) > 0 {
        return next;
    }
    for neighbor in neighbors_of(cell, next.len()) {
        next = reveal_area(next, neighbor);
    }
    next
}

/// Puts a flag on a covered square, or takes it away again.
pub fn toggle_flag(board: Board, cell: Cell) -> Board {
    let mut board = board;
    let square = &mut board[cell.row][cell.col];
    if !square.is_revealed {
        square.is_flagged = !square.is_flagged;
    }
    board
}

/// The number of mines minus the number of flags. It goes below 0 when
/// there are more flags than mines.
pub fn mines_left(board: &Board, mine_count: usize) -> i32 {
    let flags = board.iter().flatten().filter(|square| square.is_flagged).count();
    mine_count as i32 - flags as i32
}

/// Whether every square without a mine is revealed.
pub fn is_won(board: &Board) -> bool {
    board.iter().flatten().all(|square| square.is_mine || square.is_revealed)
}

/// The board with every mine revealed, except the ones under a flag.
pub fn reveal_mines(board: Board) -> Board {
    let mut board = board;
    for row in &mut board {
        for square in row {
            if square.is_mine && !square.is_flagged {
                square.is_revealed = true;
            }
        }
    }
    board
}

/// Clicking a revealed number: once as many flags as its number surround it,
/// reveals all its other neighbors.
pub fn chord(board: Board, cell: Cell) -> Board {
    let neighbors = neighbors_of(cell, board.len());
    let flags = neighbors.iter().filter(|neighbor| board[neighbor.row][neighbor.col].is_flagged).count();
    if !board[cell.row][cell.col].is_revealed || flags != count_mines_around(&board, cell) {
        return board;
    }
    let mut next = board;
    for neighbor in neighbors {
        next = reveal_area(next, neighbor);
    }
    next
}
