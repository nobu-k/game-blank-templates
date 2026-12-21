//! The steps of Lights Out, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{board_from, draw};
use crate::model::{Board, Cell};

const BOARD: &str = "board (row 0 is the top row)";

fn dark() -> Board {
    board_from(". . .\n. . .\n. . .")
}

fn plus() -> Board {
    board_from(". # .\n# # #\n. # .")
}

fn uneven() -> Board {
    board_from("# . .\n# . #\n. . .")
}

fn corner() -> Board {
    board_from(". . .\n. . .\n. . #")
}

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

fn on_board(check: Check, board: &Board) -> Check {
    check.with_context(BOARD, draw(board, &[]))
}

fn describe_board(board: &Board) -> String {
    draw(board, &[])
}

/// One cell per line, sorted, because their order doesn't matter.
#[allow(clippy::ptr_arg)] // Check::new hands the describer a &Vec, so it can't take a slice.
fn describe_cells(cells: &Vec<Cell>) -> String {
    let mut cells = cells.clone();
    cells.sort();
    if cells.is_empty() { "an empty Vec".to_owned() } else { cells.iter().map(|cell| format!("{cell:?}")).collect::<Vec<_>>().join("\n") }
}

/// A grid as big as the board with an x on every cell in the Vec.
fn describe_presses_on(board: &Board, cells: &[Cell]) -> String {
    let blank: Board = board.iter().map(|lights| vec![false; lights.len()]).collect();
    let count = if cells.len() == 1 { "1 press".to_owned() } else { format!("{} presses", cells.len()) };
    format!("{}\n({count}, at the x)", draw(&blank, cells))
}

/// A random that gives these numbers, one after the other, again and again.
fn numbers(values: &'static [f64]) -> impl FnMut() -> f64 {
    let mut next = 0;
    move || {
        let value = values[next % values.len()];
        next += 1;
        value
    }
}

fn is_lit(rules: Rules) -> Vec<Check> {
    [(cell(0, 0), true), (cell(0, 1), true), (cell(1, 0), false), (cell(2, 1), true)]
        .into_iter()
        .map(|(at, expected)| on_board(check(format!("is_lit(&board, {at:?})"), move || (rules.is_lit)(&uneven(), at), expected.to_string()), &uneven()))
        .collect()
}

fn flip(rules: Rules) -> Vec<Check> {
    [
        (cell(0, 1), ". # .\n. # #\n. # ."),
        (cell(2, 2), ". # .\n# # #\n. # #"),
        (cell(-1, 0), ". # .\n# # #\n. # ."),
        (cell(1, 3), ". # .\n# # #\n. # ."),
    ]
    .into_iter()
    .map(|(at, expected)| on_board(Check::new(format!("flip(board, {at:?})"), move || (rules.flip)(plus(), at), expected, describe_board), &plus()))
    .collect()
}

fn neighbors_of(rules: Rules) -> Vec<Check> {
    vec![
        Check::new(
            "neighbors_of(Cell { col: 2, row: 1 })",
            move || (rules.neighbors_of)(cell(2, 1)),
            describe_cells(&vec![cell(1, 1), cell(3, 1), cell(2, 0), cell(2, 2)]),
            describe_cells,
        ),
        Check::new(
            "neighbors_of(Cell { col: 0, row: 0 })",
            move || (rules.neighbors_of)(cell(0, 0)),
            describe_cells(&vec![cell(-1, 0), cell(1, 0), cell(0, -1), cell(0, 1)]),
            describe_cells,
        ),
    ]
}

fn press(rules: Rules) -> Vec<Check> {
    [
        (dark(), cell(1, 1), draw(&plus(), &[])),
        (dark(), cell(0, 0), "# # .\n# . .\n. . .".to_owned()),
        (plus(), cell(1, 1), draw(&dark(), &[])),
        (uneven(), cell(2, 2), "# . .\n# . .\n. # #".to_owned()),
    ]
    .into_iter()
    .map(|(board, at, expected)| {
        let shown = board.clone();
        on_board(Check::new(format!("press(board, {at:?})"), move || (rules.press)(board.clone(), at), expected, describe_board), &shown)
    })
    .collect()
}

fn count_lit(rules: Rules) -> Vec<Check> {
    let full = board_from("# # # #\n# # # #\n# # # #\n# # # #");
    [(plus(), "5"), (corner(), "1"), (dark(), "0"), (full, "16")]
        .into_iter()
        .map(|(board, expected)| {
            let shown = board.clone();
            on_board(check("count_lit(&board)", move || (rules.count_lit)(&board), expected), &shown)
        })
        .collect()
}

fn is_solved(rules: Rules) -> Vec<Check> {
    [(dark(), "true"), (plus(), "false"), (corner(), "false")]
        .into_iter()
        .map(|(board, expected)| {
            let shown = board.clone();
            on_board(check("is_solved(&board)", move || (rules.is_solved)(&board), expected), &shown)
        })
        .collect()
}

fn random_puzzle(rules: Rules) -> Vec<Check> {
    vec![
        Check::new("random_puzzle(3, 1, &mut || 0.0)", move || (rules.random_puzzle)(3, 1, &mut || 0.0), "# # .\n# . .\n. . .", describe_board),
        Check::new(
            "random_puzzle(3, 2, &mut random), where random() gives 0.9, 0.1, 0.5 and 0.5",
            move || (rules.random_puzzle)(3, 2, &mut numbers(&[0.9, 0.1, 0.5, 0.5])),
            ". . #\n# # .\n. # .",
            describe_board,
        ),
        Check::new(
            "random_puzzle(5, 1, &mut || 0.99)",
            move || (rules.random_puzzle)(5, 1, &mut || 0.99),
            ". . . . .\n. . . . .\n. . . . .\n. . . . #\n. . . # #",
            describe_board,
        ),
        Check::new("random_puzzle(4, 0, &mut || 0.5)", move || (rules.random_puzzle)(4, 0, &mut || 0.5), ". . . .\n. . . .\n. . . .\n. . . .", describe_board),
    ]
}

fn chase_hint(rules: Rules) -> Vec<Check> {
    let top = board_from("# . .\n. . .\n. . .");
    let wide = board_from(". . . #\n. # . .\n. . . .\n# . . #");
    [
        (top, vec![cell(0, 1), cell(0, 2), cell(1, 2)]),
        (wide, vec![cell(3, 1), cell(1, 2), cell(2, 2), cell(3, 2), cell(0, 3), cell(2, 3), cell(3, 3)]),
        (corner(), vec![]),
    ]
    .into_iter()
    .map(|(board, expected)| {
        let shown = board.clone();
        let described = board.clone();
        on_board(
            Check::new(
                "chase_hint(&board)",
                move || (rules.chase_hint)(&board),
                describe_presses_on(&shown, &expected),
                move |cells: &Vec<Cell>| describe_presses_on(&described, cells),
            ),
            &shown,
        )
    })
    .collect()
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "is_lit",
            file: "step01_is_lit.rs",
            goal: "Find out whether a light is on.",
            hint: "board[row] is a row, and board[row][col] is a light in it. Mind the order: the row comes first. cell.row as usize turns the row into a usize, the type a Vec index has.",
            try_it: "Every light is on now. That is the puzzle until step 7. Pressing does nothing yet: that comes next.",
            checks: is_lit,
        },
        Step {
            name: "flip",
            file: "step02_flip.rs",
            goal: "Switch one light on or off.",
            hint: "let mut board = board; lets you change the board. Return it right away if cell.col or cell.row is below 0. Then, with col and row as usizes, switch the light only if row < board.len() and col < board[row].len(). ! turns true into false and false into true: board[row][col] = !board[row][col];",
            try_it: "Press some lights: each press switches the light you press, and only that one. Too easy? The next two steps make it a puzzle.",
            checks: flip,
        },
        Step {
            name: "neighbors_of",
            file: "step03_neighbors_of.rs",
            goal: "List the four cells around a cell.",
            hint: "The cell on the left is Cell { col: cell.col - 1, row: cell.row }. vec![a, b, c, d] makes a Vec of four.",
            try_it: "Move the mouse over the board: the light under it and its neighbors get a ring. Those are the lights a press should switch, but a press still switches only one. You'll fix that next.",
            checks: neighbors_of,
        },
        Step {
            name: "press",
            file: "step04_press.rs",
            goal: "Switch a light and its four neighbors.",
            hint: "let mut board = flip(board, cell); makes a board you can replace. Then for neighbor in neighbors_of(cell) { ... } visits the four neighbors, and board = flip(board, neighbor); switches each one. Return board after the loop.",
            try_it: "Press a light: it switches with its neighbors. This is Lights Out! Press the same light again and it all switches back.",
            checks: press,
        },
        Step {
            name: "count_lit",
            file: "step05_count_lit.rs",
            goal: "Count the lights that are on.",
            hint: "let mut total = 0; then for lights in board goes over the rows, and for &lit in lights over the lights in a row. Add 1 for each light that is true, and return total.",
            try_it: "The Lights on number at the top counts down as you switch lights off.",
            checks: count_lit,
        },
        Step {
            name: "is_solved",
            file: "step06_is_solved.rs",
            goal: "Find out whether every light is off.",
            hint: "A board is solved when the number of lights that are on is 0. count_lit(board) == 0 is true or false, and you can return that.",
            try_it: "Switch every light off: you win, and Best keeps your fewest presses. Too hard? Pick 3 × 3 and press the four corners and the middle.",
            checks: is_solved,
        },
        Step {
            name: "random_puzzle",
            file: "step07_random_puzzle.rs",
            goal: "Make a new puzzle by pressing random lights on a dark board.",
            hint: "(random() * size as f64) as i32 is a random whole number from 0 up to size - 1: as i32 drops everything after the decimal point. for _ in 0..presses repeats the right number of times. Inside it, write board = press(board, Cell { col, row });",
            try_it: "Press New game: every puzzle is different now, and each one can be solved. Try the other sizes too.",
            checks: random_puzzle,
        },
        Step {
            name: "chase_hint",
            file: "step08_chase_hint.rs",
            goal: "List the presses that chase every light down to the bottom row.",
            hint: "Two for loops, one inside the other: for row in 0..board.len() - 1 and for col in 0..board.len(). Cell { col: col as i32, row: row as i32 } makes a Cell. Use is_lit(&next, cell) to look, and push the cell below into your Vec before you press it: next = press(next, below);",
            try_it: "Press Hint and press the marked lights, in any order: every light moves down to the bottom row. Press Hint again for the top-row trick, and once more to finish.",
            checks: chase_hint,
        },
    ]
}
