//! The steps of Tic-Tac-Toe, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{board_from, draw};
use crate::model::{Board, Line, Mark};

const EMPTY: &str = ". . . / . . . / . . .";
const CENTER: &str = ". . . / . X . / . . .";
const OPENING: &str = "X . . / . O . / . . X";
const MIXED: &str = "X . O / . X . / O . .";
const X_TOP: &str = "X X X / O O . / . . .";
const O_DIAGONAL: &str = "O X X / . O . / X . O";
const O_COLUMN: &str = "X . O / X . O / . X O";
const FULL: &str = "X O X / X O O / O X X";
const ALMOST_FULL: &str = "X O X / X O O / O X .";
const TWO_PAIRS: &str = "X X . / O O . / . . .";
const BLOCKED: &str = "X X O / . O . / . . .";
const FORK: &str = "X . X / . O . / O . X";

/// Shows the board a check is about.
fn on_board(check: Check, drawing: &str) -> Check {
    check.with_context("board", draw(&board_from(drawing)))
}

/// Sorted, because their order doesn't matter.
#[allow(clippy::ptr_arg)] // Check::new hands the describer a &Vec, so it can't take a slice.
fn describe_squares(squares: &Vec<usize>) -> String {
    let mut squares = squares.clone();
    squares.sort();
    format!("{squares:?}")
}

fn place_mark(rules: Rules) -> Vec<Check> {
    let shown = |board: &Board| draw(board);
    vec![
        on_board(Check::new("place_mark(board, 4, Mark::X)", move || (rules.place_mark)(board_from(EMPTY), 4, Mark::X), draw(&board_from(CENTER)), shown), EMPTY),
        on_board(Check::new("place_mark(board, 8, Mark::O)", move || (rules.place_mark)(board_from(CENTER), 8, Mark::O), ". . .\n. X .\n. . O", shown), CENTER),
        on_board(
            Check::new("place_mark(board, 4, Mark::O), where square 4 is taken", move || (rules.place_mark)(board_from(CENTER), 4, Mark::O), draw(&board_from(CENTER)), shown),
            CENTER,
        ),
    ]
}

fn next_mark(rules: Rules) -> Vec<Check> {
    [(EMPTY, Mark::X), (CENTER, Mark::O), ("X . . / . O . / . . .", Mark::X), (OPENING, Mark::O)]
        .into_iter()
        .map(|(drawing, expected)| on_board(check("next_mark(&board)", move || (rules.next_mark)(&board_from(drawing)), format!("{expected:?}")), drawing))
        .collect()
}

fn empty_squares(rules: Rules) -> Vec<Check> {
    [(EMPTY, "[0, 1, 2, 3, 4, 5, 6, 7, 8]"), (MIXED, "[1, 3, 5, 7, 8]"), (FULL, "[]")]
        .into_iter()
        .map(|(drawing, expected)| on_board(Check::new("empty_squares(&board)", move || (rules.empty_squares)(&board_from(drawing)), expected, describe_squares), drawing))
        .collect()
}

fn three_in_a_row(rules: Rules) -> Vec<Check> {
    let on = move |drawing: &'static str, line: Line, expected: bool| {
        on_board(check(format!("three_in_a_row(&board, {line:?})"), move || (rules.three_in_a_row)(&board_from(drawing), line), expected.to_string()), drawing)
    };
    vec![on(X_TOP, [0, 1, 2], true), on(X_TOP, [3, 4, 5], false), on(O_DIAGONAL, [0, 4, 8], true), on(O_DIAGONAL, [2, 4, 6], false), on(EMPTY, [0, 1, 2], false)]
}

fn winner(rules: Rules) -> Vec<Check> {
    [(X_TOP, Some(Mark::X)), (O_COLUMN, Some(Mark::O)), (O_DIAGONAL, Some(Mark::O)), (FULL, None), (EMPTY, None)]
        .into_iter()
        .map(|(drawing, expected)| on_board(check("winner(&board)", move || (rules.winner)(&board_from(drawing)), format!("{expected:?}")), drawing))
        .collect()
}

fn is_full(rules: Rules) -> Vec<Check> {
    [(EMPTY, false), (FULL, true), (ALMOST_FULL, false)]
        .into_iter()
        .map(|(drawing, expected)| on_board(check("is_full(&board)", move || (rules.is_full)(&board_from(drawing)), expected.to_string()), drawing))
        .collect()
}

fn winning_move(rules: Rules) -> Vec<Check> {
    let find = move |drawing: &'static str, mark: Mark, expected: Option<usize>| {
        on_board(check(format!("winning_move(&board, Mark::{mark:?})"), move || (rules.winning_move)(&board_from(drawing), mark), format!("{expected:?}")), drawing)
    };
    vec![find(TWO_PAIRS, Mark::X, Some(2)), find(TWO_PAIRS, Mark::O, Some(5)), find(BLOCKED, Mark::O, Some(6)), find(BLOCKED, Mark::X, None), find(EMPTY, Mark::X, None)]
}

fn minimax(rules: Rules) -> Vec<Check> {
    let value = move |drawing: &'static str, mark: Mark, expected: i32, turn: Option<Mark>| {
        let check = on_board(check(format!("minimax(&board, Mark::{mark:?})"), move || (rules.minimax)(&board_from(drawing), mark), expected.to_string()), drawing);
        match turn {
            Some(turn) => check.with_context("whose turn", format!("{turn:?}")),
            None => check,
        }
    };
    vec![
        value(X_TOP, Mark::X, 1, None),
        value(FULL, Mark::O, 0, None),
        value(TWO_PAIRS, Mark::X, 1, Some(Mark::X)),
        value(FORK, Mark::O, -1, Some(Mark::O)),
        value(OPENING, Mark::O, 0, Some(Mark::O)),
    ]
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "place_mark",
            file: "step01_place_mark.rs",
            goal: "Put a mark on an empty square.",
            hint: "let mut board = board; lets you change the board. board[square].is_none() tells whether that square is empty, and board[square] = Some(mark) puts the mark there. Return board at the end, changed or not.",
            try_it: "Click a square or press a key from 1 to 9: an X appears. They're all X's for now.",
            checks: place_mark,
        },
        Step {
            name: "next_mark",
            file: "step02_next_mark.rs",
            goal: "Find out whose turn it is.",
            hint: "Make two counters, let mut xs = 0; and let mut os = 0;. for &square in board goes over the squares, and square == Some(Mark::X) tells whether one holds an X.",
            try_it: "X and O take turns now. Choose 2 players and play both sides: the computer can't find a free square yet. Click a taken square too: nothing happens.",
            checks: next_mark,
        },
        Step {
            name: "empty_squares",
            file: "step03_empty_squares.rs",
            goal: "List the numbers of the empty squares.",
            hint: "Make an empty Vec with let mut empty = Vec::new();. for square in 0..9 goes over the square numbers. board[square].is_none() tells whether a square is empty, and empty.push(square) adds its number.",
            try_it: "Choose 1 player: the computer answers each move with an O on a random free square. Nobody wins yet, not even with three in a row.",
            checks: empty_squares,
        },
        Step {
            name: "three_in_a_row",
            file: "step04_three_in_a_row.rs",
            goal: "Tell whether a line has three of the same mark.",
            hint: "let [a, b, c] = line; gives the three numbers names. Then check that board[a].is_some(), compare board[a], board[b] and board[c] with ==, and join the tests with &&.",
            try_it: "Get three in a row: the line lights up. The game still goes on, though.",
            checks: three_in_a_row,
        },
        Step {
            name: "winner",
            file: "step05_winner.rs",
            goal: "Find the mark with three in a row, if there is one.",
            hint: "Loop over the lines with for line in LINES. As soon as three_in_a_row(board, line) is true, return what's on one of its squares: board[line[0]] is already an Option<Mark>, with the mark in it. After the loop, return None.",
            try_it: "Win a game: it ends, says who won and how, and counts it at the top. Try to lose one too.",
            checks: winner,
        },
        Step {
            name: "is_full",
            file: "step06_is_full.rs",
            goal: "Tell whether every square has a mark.",
            hint: "You already have a function that lists the empty squares. How long is that Vec when the board is full? .len() or .is_empty() tells you.",
            try_it: "Fill the board without three in a row: the game ends in a draw, and the Draws number counts it.",
            checks: is_full,
        },
        Step {
            name: "winning_move",
            file: "step07_winning_move.rs",
            goal: "Find a square that wins at once.",
            hint: "for square in empty_squares(board) loops over the free squares. place_mark(*board, square, mark) makes the board after that move from a copy of board, so you can try them all. winner(&after) == Some(mark) tells whether the move wins.",
            try_it: "Choose Medium: the computer takes a win when it has one, and blocks yours. Can you still beat it? Hint: make two threats at once.",
            checks: winning_move,
        },
        Step {
            name: "minimax",
            file: "step08_minimax.rs",
            goal: "Work out how the game ends if both players play perfectly.",
            hint: "Collect the results in a Vec: let mut results = Vec::new(); and results.push(...) in a for loop. results.iter().max() gives Some(&highest), so *results.iter().max().unwrap() is the highest number, and min works the same. A panic at unwrap() means results was empty because the board was full: check point 2. A stack overflow means the function never stops calling itself.",
            try_it: "Choose Hard and try to beat it. You can't: a draw is the best you can get.",
            checks: minimax,
        },
    ]
}
