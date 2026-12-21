//! The steps of Doubles, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{board_from, draw};
use crate::model::{Board, Cell, Direction, GameState, MergedRow, Moved, Turn};

const BOARD: &str = "board (. is an empty square)";

fn on_board(check: Check, board: &Board) -> Check {
    check.with_context(BOARD, draw(board))
}

fn scattered() -> Board {
    board_from(
        "
2 .  . 4
. 4  . .
8 .  2 .
. .  . 16",
    )
}

fn stuck() -> Board {
    board_from(
        "
2 4 2 4
4 2 4 2
2 4 2 4
4 2 4 2",
    )
}

fn to_move() -> Board {
    board_from(
        "
2 . 2 .
. 4 . 4
2 2 . .
. . . 2",
    )
}

fn numbered() -> Board {
    board_from(
        "
 1  2  3  4
 5  6  7  8
 9 10 11 12
13 14 15 16",
    )
}

/// The same board, drawn, to compare with what a function gave back.
fn drawn(drawing: &str) -> String {
    draw(&board_from(drawing))
}

/// One square per line, in the order of the Vec, because the order matters.
#[allow(clippy::ptr_arg)] // Check::new hands the describer a &Vec, so it can't take a slice.
fn describe_cells(cells: &Vec<Cell>) -> String {
    if cells.is_empty() { "an empty Vec".to_owned() } else { cells.iter().map(|cell| format!("{cell:?}")).collect::<Vec<_>>().join("\n") }
}

fn describe_merged(merged: &MergedRow) -> String {
    format!("row: {:?}\npoints: {}", merged.row, merged.points)
}

fn describe_moved(moved: &Moved) -> String {
    format!("{}\npoints: {}", draw(&moved.board), moved.points)
}

fn moved(drawing: &str, points: u32) -> String {
    describe_moved(&Moved { board: board_from(drawing), points })
}

fn turn(score: u32) -> Turn {
    Turn { board: scattered(), score, direction: Some(Direction::Left), added: None }
}

/// A game with a move to take back: the score was 20, and is now 28.
fn played() -> GameState {
    GameState {
        best: 120,
        best_before: 100,
        previous: Some(turn(20)),
        present: turn(28),
        keep_going: false,
        blocked: None,
        undone: false,
        round: 0,
    }
}

/// A game that has only just begun: nothing to take back.
fn fresh() -> GameState {
    GameState { previous: None, present: turn(0), ..played() }
}

fn describe_turn(turn: &Turn) -> String {
    format!("the turn with score {}", turn.score)
}

fn describe_state(state: &GameState) -> String {
    let previous = state.previous.as_ref().map_or("None".to_owned(), describe_turn);
    format!("present: {}\nprevious: {previous}\nbest: {}", describe_turn(&state.present), state.best)
}

fn empty_cells(rules: Rules) -> Vec<Check> {
    let cell = |row, col| Cell { row, col };
    [
        (board_from(". 2 . .\n4 8 2 4\n2 . 16 .\n4 2 8 2"), vec![cell(0, 0), cell(0, 2), cell(0, 3), cell(2, 1), cell(2, 3)]),
        (board_from("2 4 2 4\n4 2 4 2\n2 4 2 4\n4 2 4 ."), vec![cell(3, 3)]),
        (stuck(), vec![]),
    ]
    .into_iter()
    .map(|(board, expected)| {
        let shown = board.clone();
        on_board(Check::new("empty_cells(&board)", move || (rules.empty_cells)(&board), describe_cells(&expected), describe_cells), &shown)
    })
    .collect()
}

fn add_random_tile(rules: Rules) -> Vec<Check> {
    let add = move |random: f64, expected: &str| {
        on_board(
            Check::new(
                format!("add_random_tile(board, &mut || {random:?})"),
                move || (rules.add_random_tile)(scattered(), &mut || random),
                drawn(expected),
                draw,
            ),
            &scattered(),
        )
    };
    vec![
        add(0.0, "2 2 . 4\n. 4 . .\n8 . 2 .\n. . . 16"),
        add(0.99, "2 . . 4\n. 4 . .\n8 . 2 .\n. . 4 16"),
        add(0.5, "2 . . 4\n. 4 . .\n8 2 2 .\n. . . 16"),
        on_board(
            Check::new("add_random_tile(board, &mut || 0.0), on a full board", move || (rules.add_random_tile)(stuck(), &mut || 0.0), draw(&stuck()), draw),
            &stuck(),
        ),
    ]
}

fn slide_row(rules: Rules) -> Vec<Check> {
    [([0, 2, 0, 4], [2, 4, 0, 0]), ([2, 0, 0, 2], [2, 2, 0, 0]), ([0, 0, 0, 8], [8, 0, 0, 0]), ([2, 4, 8, 16], [2, 4, 8, 16])]
        .into_iter()
        .map(|(row, expected)| check(format!("slide_row(&{row:?})"), move || (rules.slide_row)(&row), format!("{expected:?}")))
        .collect()
}

fn merge_row(rules: Rules) -> Vec<Check> {
    [([2, 2, 4, 0], [4, 4, 0, 0], 4), ([2, 2, 2, 2], [4, 4, 0, 0], 8), ([8, 8, 8, 0], [16, 8, 0, 0], 16), ([2, 4, 2, 4], [2, 4, 2, 4], 0)]
        .into_iter()
        .map(|(row, expected, points)| {
            Check::new(
                format!("merge_row(&{row:?})"),
                move || (rules.merge_row)(&row),
                describe_merged(&MergedRow { row: expected.to_vec(), points }),
                describe_merged,
            )
        })
        .collect()
}

fn move_left(rules: Rules) -> Vec<Check> {
    [
        ("2 2 . .\n4 . 4 .\n. . . 2\n8 4 2 .", "4 . . .\n8 . . .\n2 . . .\n8 4 2 .", 12),
        ("2 2 2 2\n. . . .\n16 16 . 4\n. . . .", "4 4 . .\n. . . .\n32 4 . .\n. . . .", 40),
        (". 2 . 4\n. . . .\n4 . . 2\n. . . .", "2 4 . .\n. . . .\n4 2 . .\n. . . .", 0),
    ]
    .into_iter()
    .map(|(start, expected, points)| {
        let board = board_from(start);
        let shown = board.clone();
        on_board(Check::new("move_left(&board)", move || (rules.move_left)(&board), moved(expected, points), describe_moved), &shown)
    })
    .collect()
}

fn rotate(rules: Rules) -> Vec<Check> {
    vec![
        on_board(
            Check::new("rotate(&board)", move || (rules.rotate)(&numbered()), drawn("13 9 5 1\n14 10 6 2\n15 11 7 3\n16 12 8 4"), draw),
            &numbered(),
        ),
        on_board(Check::new("rotate(&board)", move || (rules.rotate)(&scattered()), drawn(". 8 . 2\n. . 4 .\n. 2 . .\n16 . . 4"), draw), &scattered()),
        on_board(
            Check::new(
                "rotate(&rotate(&rotate(&rotate(&board))))",
                move || (rules.rotate)(&(rules.rotate)(&(rules.rotate)(&(rules.rotate)(&numbered())))),
                draw(&numbered()),
                draw,
            ),
            &numbered(),
        ),
    ]
}

fn move_tiles(rules: Rules) -> Vec<Check> {
    [
        (Direction::Left, "4 . . .\n8 . . .\n4 . . .\n2 . . .", 16),
        (Direction::Right, ". . . 4\n. . . 8\n. . . 4\n. . . 2", 16),
        (Direction::Up, "4 4 2 4\n. 2 . 2\n. . . .\n. . . .", 4),
        (Direction::Down, ". . . .\n. . . .\n. 4 . 4\n4 2 2 2", 4),
    ]
    .into_iter()
    .map(|(direction, expected, points)| {
        on_board(
            Check::new(
                format!("move_tiles(&board, Direction::{direction:?})"),
                move || (rules.move_tiles)(&to_move(), direction),
                moved(expected, points),
                describe_moved,
            ),
            &to_move(),
        )
    })
    .collect()
}

fn can_move(rules: Rules) -> Vec<Check> {
    [
        ("a full board without pairs", stuck(), "false"),
        ("two 8s side by side", board_from("2 4 2 4\n4 2 4 2\n2 4 2 4\n4 2 8 8"), "true"),
        ("two 16s one above the other", board_from("2 4 2 16\n4 2 4 16\n2 4 2 4\n4 2 4 2"), "true"),
        ("one empty square", board_from("2 4 2 4\n4 2 4 2\n2 4 2 4\n4 2 4 ."), "true"),
    ]
    .into_iter()
    .map(|(note, board, expected)| {
        let shown = board.clone();
        on_board(check(format!("can_move(&board), {note}"), move || (rules.can_move)(&board), expected), &shown)
    })
    .collect()
}

fn highest_tile(rules: Rules) -> Vec<Check> {
    [
        (scattered(), "16"),
        (board_from("128 2 . .\n4 . . .\n. . . .\n. . . 2"), "128"),
        (board_from("2 4 2 4\n4 1024 4 2\n2 4 512 4\n4 2 4 2"), "1024"),
        (board_from(". . . .\n. . . .\n. . . .\n. . . ."), "0"),
    ]
    .into_iter()
    .map(|(board, expected)| {
        let shown = board.clone();
        on_board(check("highest_tile(&board)", move || (rules.highest_tile)(&board), expected), &shown)
    })
    .collect()
}

fn undo(rules: Rules) -> Vec<Check> {
    let taken_back = "present: the turn with score 20\nprevious: None\nbest: 120";
    vec![
        Check::new("undo(state), where the score was 20 and is now 28", move || (rules.undo)(played()), taken_back, describe_state),
        Check::new("undo(undo(state))", move || (rules.undo)((rules.undo)(played())), taken_back, describe_state),
        Check::new("undo(state), where previous is None", move || (rules.undo)(fresh()), describe_state(&fresh()), describe_state),
    ]
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "empty_cells",
            file: "step01_empty_cells.rs",
            goal: "List the empty squares of the board.",
            hint: "Use a loop inside a loop: for row in 0..board.len(), and inside it for col in 0..board[row].len(). Where board[row][col] == 0, cells.push(Cell { row, col }).",
            try_it: "Two 2s appear in the top left corner. New game puts them there again: the next step makes it random.",
            checks: empty_cells,
        },
        Step {
            name: "add_random_tile",
            file: "step02_add_random_tile.rs",
            goal: "Put a 2 or a 4 on a random empty square.",
            hint: "cells.len() as f64 turns the length into an f64 that random() can be multiplied by, and as usize turns the product back into an index, dropping everything after the decimal point. if random() < 0.9 { 2 } else { 4 } is a 2 nine times in ten, and otherwise a 4.",
            try_it: "Press New game a few times: the two tiles land somewhere new each time, and now and then one is a 4. The arrows still do nothing.",
            checks: add_random_tile,
        },
        Step {
            name: "slide_row",
            file: "step03_slide_row.rs",
            goal: "Slide the tiles of a row to the left.",
            hint: "Start with let mut tiles = Vec::new(); and push every number of row that isn't 0: for &value in row { ... }. Then push 0s until it is as long as row: while tiles.len() < row.len() { tiles.push(0); }",
            try_it: "Press any arrow key: the tiles slide left, and a new tile appears. Every arrow goes left for now, so the tiles soon get stuck: press New game for more.",
            checks: slide_row,
        },
        Step {
            name: "merge_row",
            file: "step04_merge_row.rs",
            goal: "Merge equal neighbors into one tile worth double.",
            hint: "In a for index in 0..result.len() - 1 loop, the test is result[index] != 0 && result[index] == result[index + 1]. result[index] *= 2 doubles a number. Don't forget slide_row(&result) at the end.",
            try_it: "Slide two equal tiles together: they become one, worth double. Every arrow still goes left, so press New game when nothing moves. Score stays at 0: that's the next step.",
            checks: merge_row,
        },
        Step {
            name: "move_left",
            file: "step05_move_left.rs",
            goal: "Move every row left and add up the points.",
            hint: "Start with let mut rows = Vec::new(); and let mut points = 0;. In a for row in board loop, let merged = merge_row(&slide_row(row)); then add merged.points to points and push merged.row onto rows. Return Moved { board: rows, points }.",
            try_it: "Merge some tiles: Score goes up by the number on every new tile, and Best keeps your highest score.",
            checks: move_left,
        },
        Step {
            name: "rotate",
            file: "step06_rotate.rs",
            goal: "Turn the board a quarter turn clockwise.",
            hint: "Row i of the turned board is column i of the old one, read from the bottom up. for old in board.iter().rev() goes over the old rows from the bottom up, and old[i] is the number in column i. Make a new row like that for every i in 0..board.len(), and push it onto the new board.",
            try_it: "Press the right arrow key: the tiles slide right. Behind the scenes, the board turns round, slides left and turns back. Up and down still go left.",
            checks: rotate,
        },
        Step {
            name: "move_tiles",
            file: "step07_move_tiles.rs",
            goal: "Make every arrow work: turn, move left, turn back.",
            hint: "One quarter turn puts the bottom edge on the left, so Down needs 1 turn and Up needs 3. A match finds the turns: let turns = match direction { Direction::Left => 0, ... };. Start with let mut turned = board.clone();, then for _ in 0..turns { turned = rotate(&turned); }. After move_left, turn its board 4 - turns more times.",
            try_it: "All four arrow keys work, and so do W A S D and dragging across the board with the mouse. This is Doubles! Make a 1024 if you can.",
            checks: move_tiles,
        },
        Step {
            name: "can_move",
            file: "step08_can_move.rs",
            goal: "Find out whether any move is left.",
            hint: "!empty_cells(board).is_empty() || ... puts the tests together: || stops at the first one that is true.",
            try_it: "Play until the board is full and nothing can merge: the game tells you it's over, and New game starts another.",
            checks: can_move,
        },
        Step {
            name: "highest_tile",
            file: "step09_highest_tile.rs",
            goal: "Find the highest number on the board.",
            hint: "Start with let mut highest = 0;, and go over every number in every row: for row in board { for &value in row { ... } }. highest.max(value) is the bigger of the two.",
            try_it: "The numbers above the board light up as far as your highest tile. Make a 1024 and the game congratulates you, then lets you keep going.",
            checks: highest_tile,
        },
        Step {
            name: "undo",
            file: "step10_undo.rs",
            goal: "Take back the last move.",
            hint: "let mut state = state; lets you change the state. state.previous.take() takes the turn out of previous, leaving None there, and gives Some(turn), or None if there was none. if let Some(turn) = state.previous.take() { ... } runs only when there was one.",
            try_it: "Make a move, then press Undo, or U on the keyboard: the move and its new tile are gone. Press it again: only one move can be taken back.",
            checks: undo,
        },
    ]
}
