//! The steps of Peg Solitaire, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{board_from, draw, draw_with_numbers};
use crate::model::{Board, Cell};

const BOARD: &str = "board (o is a peg, . an empty hole)";

// Each check gets its own copy of a board, so one that a step changed by
// mistake can't spoil the checks after it.
const START: &str = "
      o o o
      o o o
  o o o o o o o
  o o o . o o o
  o o o o o o o
      o o o
      o o o
";

const MIDDLE: &str = "
      o . o
      o . o
  o o o o . o o
  o . o o o . o
  o o . o o o o
      o o .
      . o o
";

const AFTER_ONE: &str = "
      o o o
      o . o
  o o o . o o o
  o o o o o o o
  o o o o o o o
      o o o
      o o o
";

const AFTER_TWO: &str = "
      o o o
      o . o
  o . . o o o o
  o o o o o o o
  o o o o o o o
      o o o
      o o o
";

const ONE_PEG: &str = "
      . . .
      . . .
  . . . . . . .
  . . . . . . .
  . . . . . . o
      . . .
      . . .
";

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

fn on_board(check: Check, board: &Board) -> Check {
    check.with_context(BOARD, draw_with_numbers(board))
}

/// One cell per line, sorted, because their order doesn't matter.
#[allow(clippy::ptr_arg)] // checks describe what a function returned: a Vec
fn describe_cells(cells: &Vec<Cell>) -> String {
    let mut cells = cells.clone();
    cells.sort();
    if cells.is_empty() { "an empty Vec".to_owned() } else { cells.iter().map(|cell| format!("{cell:?}")).collect::<Vec<_>>().join("\n") }
}

fn drawn(board: &Board) -> String {
    draw(board, &[])
}

fn is_on_board(rules: Rules) -> Vec<Check> {
    [(cell(3, 3), true), (cell(6, 4), true), (cell(1, 1), false), (cell(5, 6), false), (cell(-1, 3), false)]
        .into_iter()
        .map(|(at, expected)| check(format!("is_on_board({at:?})"), move || (rules.is_on_board)(at), expected.to_string()))
        .collect()
}

fn peg_at(rules: Rules) -> Vec<Check> {
    [(cell(3, 2), true), (cell(0, 4), true), (cell(3, 3), false), (cell(0, 0), false), (cell(3, 9), false), (cell(-1, 3), false)]
        .into_iter()
        .map(|(at, expected)| {
            let call = format!("peg_at(&board, {at:?})");
            on_board(check(call, move || (rules.peg_at)(&board_from(START), at), expected.to_string()), &board_from(START))
        })
        .collect()
}

fn middle_of(rules: Rules) -> Vec<Check> {
    [
        (cell(3, 1), cell(3, 3), cell(3, 2)),
        (cell(5, 3), cell(3, 3), cell(4, 3)),
        (cell(2, 4), cell(4, 4), cell(3, 4)),
        (cell(4, 6), cell(4, 4), cell(4, 5)),
    ]
    .into_iter()
    .map(|(from, to, expected)| check(format!("middle_of({from:?}, {to:?})"), move || (rules.middle_of)(from, to), format!("{expected:?}")))
    .collect()
}

fn can_jump(rules: Rules) -> Vec<Check> {
    [
        (START, cell(3, 1), cell(3, 3), true, ""),
        (START, cell(3, 0), cell(3, 3), false, ", three holes away"),
        (MIDDLE, cell(4, 6), cell(2, 4), false, ", diagonally"),
        (MIDDLE, cell(3, 2), cell(3, 0), false, ", with no peg in between"),
        (MIDDLE, cell(2, 4), cell(2, 6), false, ", from an empty hole"),
    ]
    .into_iter()
    .map(|(drawing, from, to, expected, why)| {
        let call = format!("can_jump(&board, {from:?}, {to:?}){why}");
        on_board(check(call, move || (rules.can_jump)(&board_from(drawing), from, to), expected.to_string()), &board_from(drawing))
    })
    .collect()
}

fn jump(rules: Rules) -> Vec<Check> {
    let after_middle = "
      o . o
      o . o
  o o o o o o o
  o . o o . . o
  o o . o . o o
      o o .
      . o o
";
    [(START, cell(3, 1), cell(3, 3), AFTER_ONE), (MIDDLE, cell(4, 4), cell(4, 2), after_middle)]
        .into_iter()
        .map(|(drawing, from, to, expected)| {
            let call = format!("jump(board, {from:?}, {to:?})");
            on_board(Check::new(call, move || (rules.jump)(board_from(drawing), from, to), drawn(&board_from(expected)), drawn), &board_from(drawing))
        })
        .collect()
}

fn jumps_from(rules: Rules) -> Vec<Check> {
    [
        (START, cell(3, 1), vec![cell(3, 3)]),
        (MIDDLE, cell(3, 3), vec![cell(1, 3), cell(5, 3), cell(3, 1)]),
        (MIDDLE, cell(6, 4), vec![]),
        (MIDDLE, cell(1, 3), vec![]),
    ]
    .into_iter()
    .map(|(drawing, at, expected)| {
        let call = format!("jumps_from(&board, {at:?})");
        on_board(Check::new(call, move || (rules.jumps_from)(&board_from(drawing), at), describe_cells(&expected), describe_cells), &board_from(drawing))
    })
    .collect()
}

fn pegs_left(rules: Rules) -> Vec<Check> {
    [(START, 32), (MIDDLE, 25), (ONE_PEG, 1)]
        .into_iter()
        .map(|(drawing, expected)| {
            on_board(check("pegs_left(&board)", move || (rules.pegs_left)(&board_from(drawing)), expected.to_string()), &board_from(drawing))
        })
        .collect()
}

fn any_jump_left(rules: Rules) -> Vec<Check> {
    let stuck = "
      . o .
      . . .
  o . . . . . .
  . . . . . . .
  . . . o . . o
      . . .
      . . .
";
    let corner = "
      . . .
      . . .
  . . . . . . .
  . . . o . . .
  . . . . . . .
      . . .
      . o o
";
    [(START, true), (stuck, false), (corner, true)]
        .into_iter()
        .map(|(drawing, expected)| {
            on_board(check("any_jump_left(&board)", move || (rules.any_jump_left)(&board_from(drawing)), expected.to_string()), &board_from(drawing))
        })
        .collect()
}

fn rating_for(rules: Rules) -> Vec<Check> {
    [(1, true, "Perfect!"), (1, false, "Excellent"), (2, true, "Very good"), (4, false, "Good"), (9, false, "Keep trying")]
        .into_iter()
        .map(|(pegs, in_center, expected)| {
            check(format!("rating_for({pegs}, {in_center})"), move || (rules.rating_for)(pegs, in_center), format!("{expected:?}"))
        })
        .collect()
}

/// The three boards of a short game, named the way the checks call them.
fn named() -> [(&'static str, Board); 3] {
    [("start", board_from(START)), ("second", board_from(AFTER_ONE)), ("third", board_from(AFTER_TWO))]
}

fn history(names: &[&str]) -> Vec<Board> {
    names.iter().map(|name| named().into_iter().find(|(each, _)| each == name).expect("a named board").1).collect()
}

#[allow(clippy::ptr_arg)] // checks describe what a function returned: a Vec
fn describe_history(history: &Vec<Board>) -> String {
    let names: Vec<&str> =
        history.iter().map(|board| named().into_iter().find(|(_, each)| each == board).map_or("another board", |(name, _)| name)).collect();
    format!("[{}]", names.join(", "))
}

fn undo(rules: Rules) -> Vec<Check> {
    vec![
        Check::new("undo(vec![start, second, third])", move || (rules.undo)(history(&["start", "second", "third"])), "[start, second]", describe_history),
        Check::new(
            "undo(undo(vec![start, second, third]))",
            move || (rules.undo)((rules.undo)(history(&["start", "second", "third"]))),
            "[start]",
            describe_history,
        ),
        Check::new("undo(vec![start])", move || (rules.undo)(history(&["start"])), "[start]", describe_history),
    ]
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "is_on_board",
            file: "step01_is_on_board.rs",
            goal: "Give the board its cross shape.",
            hint: "Make two more true-or-false values like is_in_square: one for the middle columns (col >= 2 && col <= 4) and one for the middle rows. Then put the three together with && and ||. Parentheses make sure the || goes first.",
            try_it: "The board is a cross of 33 holes now. They all look empty: the pegs come next.",
            checks: is_on_board,
        },
        Step {
            name: "peg_at",
            file: "step02_peg_at.rs",
            goal: "Find out whether a hole has a peg in it.",
            hint: "First return false if cell.col or cell.row is below 0. Then if let Some(pegs) = board.get(cell.row as usize) { ... } runs only when there is such a row: the row comes first. Inside it, pegs.get(cell.col as usize) gives Some(&peg) for a hole, or None; == Some(&true) turns that into true or false.",
            try_it: "The pegs are in! Pick one, then the empty hole: the peg moves there, from anywhere. The real rules come over the next steps.",
            checks: peg_at,
        },
        Step {
            name: "middle_of",
            file: "step03_middle_of.rs",
            goal: "Find the hole between the start and the end of a jump.",
            hint: "Halfway between two numbers is their sum divided by 2. Dividing i32s gives a whole number: 7 / 2 is 3. Do that once for the columns and once for the rows, and return Cell { col: ..., row: ... }.",
            try_it: "Pick a peg, then point the mouse at the empty hole two holes away, or drag the peg there: the peg in between gets a cross. That's the peg a jump takes. But the peg still moves anywhere and takes nothing: the rules come next.",
            checks: middle_of,
        },
        Step {
            name: "can_jump",
            file: "step04_can_jump.rs",
            goal: "Allow only real jumps: two holes, straight, over a peg.",
            hint: "x.abs() is x without its minus sign. (cols == 2 && rows == 0) || (cols == 0 && rows == 2) is true for a straight jump of two holes.",
            try_it: "A peg only moves by jumping now: two holes, straight over a peg, into an empty hole. But the peg it jumps over stays on the board. You'll fix that next.",
            checks: can_jump,
        },
        Step {
            name: "jump",
            file: "step05_jump.rs",
            goal: "Take the peg that was jumped over off the board.",
            hint: "let middle = middle_of(from, to); gives you its cell. Then set next[middle.row as usize][middle.col as usize] to false, the same way as the line for from.",
            try_it: "Jump: the peg you jump over comes off the board. This is Peg Solitaire! How few pegs can you leave?",
            checks: jump,
        },
        Step {
            name: "jumps_from",
            file: "step06_jumps_from.rs",
            goal: "List the holes a peg can jump to.",
            hint: "The cell two to the left is Cell { col: cell.col - 2, row: cell.row }. Make an empty Vec with let mut found = Vec::new();, go over the four cells with for to in [a, b, c, d], and found.push(to) each one for which can_jump(board, cell, to) is true.",
            try_it: "Pick a peg: the holes it can jump to light up. After a jump, the peg stays picked as long as it can jump again, so you can make a chain of jumps.",
            checks: jumps_from,
        },
        Step {
            name: "pegs_left",
            file: "step07_pegs_left.rs",
            goal: "Count the pegs on the board.",
            hint: "let mut count = 0; then for pegs in board { for peg in pegs { ... } } goes over every hole: add 1 for each one where *peg is true. Return count at the end.",
            try_it: "The Pegs number at the top counts down with every jump.",
            checks: pegs_left,
        },
        Step {
            name: "any_jump_left",
            file: "step08_any_jump_left.rs",
            goal: "Find out whether any peg can still jump.",
            hint: "for row in 0..board.len() goes through the rows. Inside it, for col in 0..board[row].len() goes through the columns. Cell { col: col as i32, row: row as i32 } is their cell, and !jumps_from(board, that cell).is_empty() is true when it has a jump.",
            try_it: "Play until no jump is left: the game ends, and Best keeps the fewest pegs you've left.",
            checks: any_jump_left,
        },
        Step {
            name: "rating_for",
            file: "step09_rating_for.rs",
            goal: "Rate a finished game.",
            hint: "A row of if blocks, each with its own return, from the best rating down. pegs == 1 && peg_in_center checks both at once. The last line gives what's left over.",
            try_it: "Finish a game: the panel over the board rates it now. One peg in the center is perfect, and it's hard!",
            checks: rating_for,
        },
        Step {
            name: "undo",
            file: "step10_undo.rs",
            goal: "Go back one jump.",
            hint: "let mut history = history; lets you change it. history.pop() takes the last board off, and history.len() is how many boards there are.",
            try_it: "Make some jumps, then press Undo, or Ctrl+Z: they come back one at a time, all the way to the start. Now go for one peg in the center!",
            checks: undo,
        },
    ]
}
