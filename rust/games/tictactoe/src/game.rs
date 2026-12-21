//! The logic of Tic-Tac-Toe as small functions, in the order in which the
//! exercises in learn/tictactoe build them up. Each is the solution to one exercise.

use crate::model::{Board, LINES, Line, Mark};

/// The board with mark on square, or the same board if it's taken. It owns
/// the board it gets (a copy), so it may change it and give it back.
pub fn place_mark(board: Board, square: usize, mark: Mark) -> Board {
    let mut board = board;
    if board[square].is_none() {
        board[square] = Some(mark);
    }
    board
}

/// Whose turn it is. X begins, so it's X's turn whenever both have played
/// equally often.
pub fn next_mark(board: &Board) -> Mark {
    let xs = board.iter().filter(|&&square| square == Some(Mark::X)).count();
    let os = board.iter().filter(|&&square| square == Some(Mark::O)).count();
    if xs == os { Mark::X } else { Mark::O }
}

/// The numbers of the squares without a mark, from low to high.
pub fn empty_squares(board: &Board) -> Vec<usize> {
    (0..board.len()).filter(|&square| board[square].is_none()).collect()
}

/// Whether the three squares of line hold the same mark.
pub fn three_in_a_row(board: &Board, line: Line) -> bool {
    let [a, b, c] = line;
    board[a].is_some() && board[a] == board[b] && board[a] == board[c]
}

/// The mark with three in a row, or None if nobody has one.
pub fn winner(board: &Board) -> Option<Mark> {
    for line in LINES {
        if three_in_a_row(board, line) {
            return board[line[0]];
        }
    }
    None
}

/// Whether every square has a mark.
pub fn is_full(board: &Board) -> bool {
    empty_squares(board).is_empty()
}

/// A square where mark gets three in a row at once, or None if none does.
pub fn winning_move(board: &Board, mark: Mark) -> Option<usize> {
    empty_squares(board).into_iter().find(|&square| winner(&place_mark(*board, square, mark)) == Some(mark))
}

/// How the game ends for mark if both players play perfectly from here:
/// 1 if mark wins, 0 for a draw and -1 if mark loses.
pub fn minimax(board: &Board, mark: Mark) -> i32 {
    if let Some(won) = winner(board) {
        return if won == mark { 1 } else { -1 };
    }
    if is_full(board) {
        return 0;
    }
    let turn = next_mark(board);
    let results: Vec<i32> = empty_squares(board).into_iter().map(|square| minimax(&place_mark(*board, square, turn), mark)).collect();
    if turn == mark { *results.iter().max().unwrap() } else { *results.iter().min().unwrap() }
}
