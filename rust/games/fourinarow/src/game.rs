//! The logic of Four in a Row as small functions, in the order in which the
//! exercises in learn/fourinarow build them up. Each is the solution to one exercise.

use crate::model::{Board, COLS, Cell, DIRECTIONS, Direction, Disc, ROWS, Win};

/// The row where a disc dropped into col lands, or None if col is full.
pub fn lowest_empty_row(board: &Board, col: usize) -> Option<usize> {
    (0..ROWS).rev().find(|&row| board[row][col].is_none())
}

/// The board with disc dropped into col, or the same board if it's full. It
/// owns the board it gets (a copy), so it may change it and give it back.
pub fn drop_disc(board: Board, col: usize, disc: Disc) -> Board {
    let mut board = board;
    if let Some(row) = lowest_empty_row(&board, col) {
        board[row][col] = Some(disc);
    }
    board
}

/// Whose turn it is. Red begins, so it's red's turn whenever both have
/// played equally often.
pub fn next_disc(board: &Board) -> Disc {
    let count = |disc: Disc| board.iter().flatten().filter(|&&space| space == Some(disc)).count();
    if count(Disc::Red) == count(Disc::Yellow) { Disc::Red } else { Disc::Yellow }
}

/// The columns that still have room, from left to right.
pub fn valid_columns(board: &Board) -> Vec<usize> {
    (0..COLS).filter(|&col| board[0][col].is_none()).collect()
}

/// The four cells from start on in direction, if they all hold the same
/// disc, or an empty Vec if they don't.
pub fn line_of_four(board: &Board, start: Cell, direction: Direction) -> Vec<Cell> {
    let disc_at = |cell: Cell| {
        let row = usize::try_from(cell.row).ok()?;
        let col = usize::try_from(cell.col).ok()?;
        *board.get(row)?.get(col)?
    };
    let Some(disc) = disc_at(start) else { return Vec::new() };
    let cells: Vec<Cell> =
        (0..4).map(|step| Cell { col: start.col + step * direction.col, row: start.row + step * direction.row }).collect();
    if cells.iter().all(|&cell| disc_at(cell) == Some(disc)) { cells } else { Vec::new() }
}

/// Who has four in a row, and where, or None if nobody has.
pub fn winner(board: &Board) -> Option<Win> {
    for (row, spaces) in board.iter().enumerate() {
        for (col, space) in spaces.iter().enumerate() {
            let Some(disc) = *space else { continue };
            for direction in DIRECTIONS {
                let cells = line_of_four(board, Cell { col: col as i32, row: row as i32 }, direction);
                if cells.len() == 4 {
                    return Some(Win { disc, cells });
                }
            }
        }
    }
    None
}

/// Whether every space has a disc.
pub fn is_full(board: &Board) -> bool {
    valid_columns(board).is_empty()
}

/// A column where disc gets four in a row at once, or None if none does.
pub fn winning_column(board: &Board, disc: Disc) -> Option<usize> {
    valid_columns(board).into_iter().find(|&col| winner(&drop_disc(*board, col, disc)).is_some_and(|won| won.disc == disc))
}

/// How the game goes for disc if both players play their best for the next
/// depth discs: 1 if disc surely wins by then, -1 if it surely loses, and 0
/// if that's not decided yet, or it's a draw.
pub fn minimax(board: &Board, disc: Disc, depth: u32) -> i32 {
    if let Some(won) = winner(board) {
        return if won.disc == disc { 1 } else { -1 };
    }
    if depth == 0 || is_full(board) {
        return 0;
    }
    let turn = next_disc(board);
    let results: Vec<i32> = valid_columns(board).into_iter().map(|col| minimax(&drop_disc(*board, col, turn), disc, depth - 1)).collect();
    if turn == disc { *results.iter().max().unwrap() } else { *results.iter().min().unwrap() }
}
