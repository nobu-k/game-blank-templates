//! The steps of Minesweeper, in order, with the checks that tell when each one works.
//!
//! The web and Python versions also check that reveal, toggle_flag and
//! reveal_mines leave the board they get unchanged. Here those functions own
//! the board they get, so there is nothing to check.

use std::collections::HashSet;

use kit::Random;
use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{KEY, board_from, draw, draw_cells};
use crate::model::{Board, Cell};

const BOARD: &str = "board (row 0 is the top row)";

fn cell(col: usize, row: usize) -> Cell {
    Cell { col, row }
}

/// Random numbers from 0 up to 1, the same ones for the same seed.
fn random_from(seed: u64) -> impl FnMut() -> f64 {
    let mut random = Random::seeded(seed);
    move || random.next_f64()
}

fn on_board(check: Check, board: &Board) -> Check {
    check.with_context(BOARD, draw(board)).with_context("key", KEY)
}

/// A check of a function that returns a new board.
fn board_check(call: String, run: impl Fn() -> Board + 'static, expected: &str, board: &Board) -> Check {
    on_board(Check::new(call, run, expected, draw), board)
}

/// One cell per line, sorted, because their order doesn't matter.
#[allow(clippy::ptr_arg)] // Check::new hands the describer a &Vec, so it can't take a slice.
fn describe_cells(cells: &Vec<Cell>) -> String {
    let mut cells = cells.clone();
    cells.sort();
    if cells.is_empty() { "an empty Vec".to_owned() } else { cells.iter().map(|cell| format!("{cell:?}")).collect::<Vec<_>>().join("\n") }
}

/// What is right and wrong about a Vec of mines.
fn describe_mines(size: usize, safe_cell: Cell) -> impl Fn(&Vec<Cell>) -> String {
    move |mines| {
        let amount = |count: usize| if count == 0 { "none".to_owned() } else { count.to_string() };
        let taken = mines.len() - mines.iter().collect::<HashSet<_>>().len();
        let off = mines.iter().filter(|mine| mine.col >= size || mine.row >= size).count();
        let near = mines.iter().filter(|mine| mine.col.abs_diff(safe_cell.col) <= 1 && mine.row.abs_diff(safe_cell.row) <= 1).count();
        format!(
            "{} mines\n{} on a square that already has one\n{} off the board\n{} on or next to {safe_cell:?}",
            mines.len(),
            amount(taken),
            amount(off),
            amount(near)
        )
    }
}

/// How describe_mines describes a Vec without mistakes.
fn all_fine(count: usize, safe_cell: Cell) -> String {
    format!("{count} mines\nnone on a square that already has one\nnone off the board\nnone on or next to {safe_cell:?}")
}

fn same_or_different(pair: &(Vec<Cell>, Vec<Cell>)) -> String {
    if describe_cells(&pair.0) == describe_cells(&pair.1) { "the same mines".into() } else { "different mines".into() }
}

const PLAIN: &str = "
. . .
. f .
. . .";

const SCATTERED: &str = "
* . . .
. . * .
* . . *
. . . .";

const FIELD: &str = "
. . . . .
. . . . .
. . . * .
. . . . .
* . . . .";

const FLAGGING: &str = "
* . .
. 1 .
. . f";

const LOST: &str = "
* 1 . .
1 1 f .
. . . F
X . * .";

const CHORDABLE: &str = "
. . . .
. 1 . .
. . F .
. . . .";

fn reveal(rules: Rules) -> Vec<Check> {
    [(cell(1, 0), ". 0 .\n. f .\n. . ."), (cell(2, 2), ". . .\n. f .\n. . 0"), (cell(1, 1), ". . .\n. f .\n. . .")]
        .into_iter()
        .map(|(at, expected)| board_check(format!("reveal(board, {at:?})"), move || (rules.reveal)(board_from(PLAIN), at), expected, &board_from(PLAIN)))
        .collect()
}

fn neighbors_of(rules: Rules) -> Vec<Check> {
    [
        (cell(4, 2), 9, vec![cell(3, 1), cell(4, 1), cell(5, 1), cell(3, 2), cell(5, 2), cell(3, 3), cell(4, 3), cell(5, 3)]),
        (cell(0, 0), 9, vec![cell(1, 0), cell(0, 1), cell(1, 1)]),
        (cell(8, 5), 9, vec![cell(7, 4), cell(8, 4), cell(7, 5), cell(7, 6), cell(8, 6)]),
        (cell(15, 15), 16, vec![cell(14, 14), cell(15, 14), cell(14, 15)]),
    ]
    .into_iter()
    .map(|(at, size, expected)| {
        Check::new(format!("neighbors_of({at:?}, {size})"), move || (rules.neighbors_of)(at, size), describe_cells(&expected), describe_cells)
    })
    .collect()
}

fn place_mines(rules: Rules) -> Vec<Check> {
    let center = cell(4, 4);
    let corner = cell(15, 0);
    let twice = move |first: u64, second: u64| {
        move || ((rules.place_mines)(9, 10, center, &mut random_from(first)), (rules.place_mines)(9, 10, center, &mut random_from(second)))
    };
    vec![
        Check::new(
            format!("place_mines(9, 10, {center:?}, &mut random)"),
            move || (rules.place_mines)(9, 10, center, &mut random_from(1)),
            all_fine(10, center),
            describe_mines(9, center),
        ),
        Check::new(
            format!("place_mines(16, 40, {corner:?}, &mut random)"),
            move || (rules.place_mines)(16, 40, corner, &mut random_from(2)),
            all_fine(40, corner),
            describe_mines(16, corner),
        ),
        Check::new(
            format!("place_mines(3, 5, {:?}, &mut random)", cell(0, 0)),
            move || (rules.place_mines)(3, 5, cell(0, 0), &mut random_from(3)),
            ". . *\n. . *\n* * *\n(5 in the Vec)",
            |mines: &Vec<Cell>| format!("{}\n({} in the Vec)", draw_cells(3, mines), mines.len()),
        ),
        Check::new("place_mines(9, 10, ...) twice, with the same random numbers", twice(4, 4), "the same mines", same_or_different),
        Check::new("place_mines(9, 10, ...) twice, with other random numbers", twice(5, 6), "different mines", same_or_different),
    ]
}

fn count_mines_around(rules: Rules) -> Vec<Check> {
    [(cell(1, 1), 3), (cell(3, 3), 1), (cell(0, 0), 0), (cell(1, 3), 1)]
        .into_iter()
        .map(|(at, expected): (Cell, usize)| {
            on_board(
                check(format!("count_mines_around(&board, {at:?})"), move || (rules.count_mines_around)(&board_from(SCATTERED), at), expected.to_string()),
                &board_from(SCATTERED),
            )
        })
        .collect()
}

fn reveal_area(rules: Rules) -> Vec<Check> {
    let flagged = FIELD.replacen(". . . . .", ". . . . f", 1);
    [
        (FIELD.to_owned(), cell(0, 0), "0 0 0 0 0\n0 0 1 1 1\n0 0 1 * .\n1 1 1 . .\n* . . . ."),
        (FIELD.to_owned(), cell(4, 4), ". . . . .\n. . . . .\n. . . * .\n. 1 1 1 1\n* 1 0 0 0"),
        (FIELD.to_owned(), cell(2, 1), ". . . . .\n. . 1 . .\n. . . * .\n. . . . .\n* . . . ."),
        (flagged, cell(0, 0), "0 0 0 0 f\n0 0 1 1 1\n0 0 1 * .\n1 1 1 . .\n* . . . ."),
        (FIELD.to_owned(), cell(0, 4), ". . . . .\n. . . . .\n. . . * .\n. . . . .\nX . . . ."),
    ]
    .into_iter()
    .map(|(drawing, at, expected)| {
        let board = board_from(&drawing);
        let shown = board.clone();
        board_check(format!("reveal_area(board, {at:?})"), move || (rules.reveal_area)(board.clone(), at), expected, &shown)
    })
    .collect()
}

fn toggle_flag(rules: Rules) -> Vec<Check> {
    [(cell(0, 0), "F . .\n. 1 .\n. . f"), (cell(2, 2), "* . .\n. 1 .\n. . ."), (cell(1, 1), "* . .\n. 1 .\n. . f")]
        .into_iter()
        .map(|(at, expected)| {
            board_check(format!("toggle_flag(board, {at:?})"), move || (rules.toggle_flag)(board_from(FLAGGING), at), expected, &board_from(FLAGGING))
        })
        .collect()
}

fn mines_left(rules: Rules) -> Vec<Check> {
    [("F . . .\n. . * .\n. f . .\n. . . *", 1), ("* . . .\n. . * .\n. . . .\n. . . *", 3), ("F f . .\n. . F .\n. f . .\n. . . *", -1)]
        .into_iter()
        .map(|(drawing, expected): (&str, i32)| {
            on_board(check("mines_left(&board, 3)", move || (rules.mines_left)(&board_from(drawing), 3), expected.to_string()), &board_from(drawing))
        })
        .collect()
}

fn is_won(rules: Rules) -> Vec<Check> {
    [("* 1 0\n1 1 0\n0 0 0", true), ("* 1 0\n1 1 0\n0 0 .", false), ("F 1 0\n1 1 0\n0 0 0", true), ("* 1 0\n1 1 0\n0 0 f", false)]
        .into_iter()
        .map(|(drawing, expected)| on_board(check("is_won(&board)", move || (rules.is_won)(&board_from(drawing)), expected.to_string()), &board_from(drawing)))
        .collect()
}

fn reveal_mines(rules: Rules) -> Vec<Check> {
    vec![
        board_check("reveal_mines(board)".into(), move || (rules.reveal_mines)(board_from(LOST)), "X 1 . .\n1 1 f .\n. . . F\nX . X .", &board_from(LOST)),
        board_check("reveal_mines(board)".into(), move || (rules.reveal_mines)(board_from("F 1\n1 1")), "F 1\n1 1", &board_from("F 1\n1 1")),
    ]
}

fn chord(rules: Rules) -> Vec<Check> {
    let unflagged = ". . . .\n. 1 . .\n. . * .\n. . . .";
    let wrong = "f . . .\n. 1 . .\n. . * .\n. . . .";
    [
        (CHORDABLE, cell(1, 1), "0 0 0 0\n0 1 1 1\n0 1 F .\n0 1 . ."),
        (unflagged, cell(1, 1), ". . . .\n. 1 . .\n. . * .\n. . . ."),
        (wrong, cell(1, 1), "f 0 0 0\n0 1 1 1\n0 1 X .\n0 1 . ."),
        (CHORDABLE, cell(3, 3), ". . . .\n. 1 . .\n. . F .\n. . . ."),
    ]
    .into_iter()
    .map(|(drawing, at, expected)| {
        board_check(format!("chord(board, {at:?})"), move || (rules.chord)(board_from(drawing), at), expected, &board_from(drawing))
    })
    .collect()
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "reveal",
            file: "step01_reveal.rs",
            goal: "Reveal the square that was clicked.",
            hint: "let mut board = board; lets you change the board, and board[cell.row][cell.col] is the square at cell. Set its is_revealed to true, but only if it has no flag, and return board at the end.",
            try_it: "Click some squares: they open. They are all empty, because there are no mines yet.",
            checks: reveal,
        },
        Step {
            name: "neighbors_of",
            file: "step02_neighbors_of.rs",
            goal: "List the up to eight squares around a square.",
            hint: "Two for loops, one inside the other, over the rows and the columns from one before to one after the cell. cell.row.saturating_sub(1) is cell.row - 1, but 0 when cell.row is 0, and (cell.row + 1).min(size - 1) is cell.row + 1, but never past the last row. Skip the cell itself.",
            try_it: "Reveal some squares: each shows how many neighbors it has, 8 in the middle, 5 along an edge and 3 in a corner. Point at one to see its covered neighbors light up.",
            checks: neighbors_of,
        },
        Step {
            name: "place_mines",
            file: "step03_place_mines.rs",
            goal: "Pick random squares for the mines, away from the first click.",
            hint: "(random() * free.len() as f64) as usize is a random position in free. free.remove(index) takes the cell at that position out of the Vec and gives it to you, ready to push onto mines.",
            try_it: "Mines hide under the squares now. The first square you reveal is always safe; keep going and you will hit one. The numbers still count neighbors, not mines. That's next.",
            checks: place_mines,
        },
        Step {
            name: "count_mines_around",
            file: "step04_count_mines_around.rs",
            goal: "Count the mines around a square.",
            hint: "Go over neighbors_of(cell, board.len()) with a for loop, and add 1 to a counter for each neighbor whose square, board[neighbor.row][neighbor.col], has is_mine. Or keep those neighbors with .iter().filter(|neighbor| ...) and .count() them.",
            try_it: "The numbers count mines now: a 2 has two mines among its neighbors. Reveal some squares and work out where a mine has to be.",
            checks: count_mines_around,
        },
        Step {
            name: "reveal_area",
            file: "step05_reveal_area.rs",
            goal: "Open everything around a square that has no mines around it.",
            hint: "In the loop, reveal_area calls itself with the board so far: next = reveal_area(next, neighbor). Every call reveals more, and a call on a square that is revealed already gives the board back at once. That is what makes it stop.",
            try_it: "Reveal a square without a number: the whole area around it opens, up to the numbers at its edge. This is Minesweeper!",
            checks: reveal_area,
        },
        Step {
            name: "toggle_flag",
            file: "step06_toggle_flag.rs",
            goal: "Put a flag on a covered square, or take it away.",
            hint: "It works like reveal in step 1: let mut board = board;, then change the square at cell, unless it's revealed. ! turns true into false and false into true, so square.is_flagged = !square.is_flagged switches it.",
            try_it: "Right-click a covered square to flag it, or point at it and press F. A flagged square won't open by accident; right-click again to take the flag away.",
            checks: toggle_flag,
        },
        Step {
            name: "mines_left",
            file: "step07_mines_left.rs",
            goal: "Count down the mines as you flag them.",
            hint: "Count the flags with two for loops: for row in board, then for square in row. A usize can't go below 0, but an i32 can, so subtract them as i32: mine_count as i32 - flags as i32.",
            try_it: "The Mines number at the top goes down with every flag. Plant too many and it goes below 0.",
            checks: mines_left,
        },
        Step {
            name: "is_won",
            file: "step08_is_won.rs",
            goal: "Find out whether the game is won.",
            hint: "Loop over every row and square, and return false as soon as you find a square without a mine that isn't revealed. After the loops, return true. Or use .iter().all(|square| ...), which is true when the test is true for every item.",
            try_it: "Reveal every safe square to win. The timer stops, the mines get their flags and the game keeps your best time for each level.",
            checks: is_won,
        },
        Step {
            name: "reveal_mines",
            file: "step09_reveal_mines.rs",
            goal: "Show where all the mines were.",
            hint: "let mut board = board; then for row in &mut board { for square in row { ... } } goes over every square, ready to change it. This time the test is about the square itself: does it have a mine, and no flag?",
            try_it: "Reveal a mine on purpose: now all the mines show. A crossed-out flag was a wrong guess.",
            checks: reveal_mines,
        },
        Step {
            name: "chord",
            file: "step10_chord.rs",
            goal: "Reveal the other neighbors of a number once its mines are flagged.",
            hint: "Count the flags among neighbors_of(cell, board.len()). If the square is revealed and that count is the same as count_mines_around(&board, cell), call reveal_area on each neighbor, the way reveal_area itself does in step 5: next = reveal_area(next, neighbor).",
            try_it: "Flag the mines around a number, then click the number: its other neighbors open at once. Was a flag wrong? Then it costs you the game.",
            checks: chord,
        },
    ]
}
