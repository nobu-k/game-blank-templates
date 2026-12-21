//! The steps of Sudoku, in order, with the checks that tell when each one works.
//!
//! The web version also checks that set_value, toggle_mark and solve leave the
//! grid or marks they get alone. Here they can't change the caller's: a Grid is
//! Copy, toggle_mark owns its marks and solve borrows the grid without mut, so
//! those checks are left out.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::grids::{draw, draw_with, grid_from};
use crate::model::{Grid, Marks, Single};

// The answers, worked out another way than learners do, to draw what to expect.
fn row_number(cell: usize) -> usize {
    cell / 9
}

fn col_number(cell: usize) -> usize {
    cell % 9
}

fn box_number(cell: usize) -> usize {
    cell / 27 * 3 + cell % 9 / 3
}

const EMPTY: Grid = [0; 81];

/// Every cell's own number, row by row from the top left.
fn cell_numbers() -> String {
    let mut lines = Vec::new();
    for row in 0..9 {
        if row == 3 || row == 6 {
            lines.push("---------+----------+---------".to_owned());
        }
        let cells: Vec<String> = (0..9).map(|col| format!("{:2}", row * 9 + col)).collect();
        lines.push([&cells[0..3], &cells[3..6], &cells[6..9]].map(|part| part.join(" ")).join(" | "));
    }
    lines.join("\n")
}

fn with_cell_numbers(check: Check) -> Check {
    check.with_context("the number of each cell", cell_numbers())
}

fn on_grid(check: Check, grid: &Grid) -> Check {
    check.with_context("grid", draw(grid))
}

/// The digits sorted, because their order doesn't matter.
#[allow(clippy::ptr_arg)] // Check::new hands the describer a &Vec, so it can't take a slice.
fn describe_digits(digits: &Vec<u8>) -> String {
    let mut digits = digits.clone();
    digits.sort();
    format!("{digits:?}")
}

fn describe_grid(grid: &Option<Grid>) -> String {
    grid.as_ref().map_or("None".to_owned(), draw)
}

fn digit_name(digit: u8) -> String {
    if digit == 0 { "empty".to_owned() } else { digit.to_string() }
}

/// What changed from before, one cell per line.
fn describe_changes(before: Grid) -> impl Fn(&Grid) -> String {
    move |after| {
        let changes: Vec<String> = (0..81)
            .filter(|&cell| after[cell] != before[cell])
            .map(|cell| format!("cell {cell}: {} → {}", digit_name(before[cell]), digit_name(after[cell])))
            .collect();
        if changes.is_empty() { "nothing changed".to_owned() } else { changes.join("\n") }
    }
}

/// The listed cells as #, and cell itself as O unless it's listed too.
fn describe_peers_of(cell: usize) -> impl Fn(&Vec<usize>) -> String {
    move |found| {
        let drawing = draw_with(|other| {
            if found.contains(&other) {
                "#"
            } else if other == cell {
                "O"
            } else {
                "."
            }
            .to_owned()
        });
        format!("{drawing}\n({} in the Vec)", found.len())
    }
}

/// The digits of the listed cells, and dots everywhere else.
fn describe_cells_on(grid: Grid) -> impl Fn(&Vec<usize>) -> String {
    move |found| {
        if found.is_empty() {
            return "an empty Vec".to_owned();
        }
        let drawing = draw_with(|cell| if found.contains(&cell) { grid[cell].to_string() } else { ".".to_owned() });
        format!("{drawing}\n({} in the Vec)", found.len())
    }
}

fn puzzle() -> Grid {
    grid_from(
        "
        . 4 . | 7 . 9 | 1 5 .
        . . . | . 8 . | 7 4 .
        . . . | 5 . 4 | 2 . .
        . . . | . 7 2 | 4 . .
        5 8 1 | . 4 . | 9 2 7
        . . 4 | 9 5 . | . . .
        . . 2 | 6 . 3 | . . .
        . 7 8 | . 9 . | . . .
        . 9 3 | 8 . 7 | . 6 .",
    )
}

fn solved() -> Grid {
    grid_from(
        "
        2 4 6 | 7 3 9 | 1 5 8
        9 3 5 | 2 8 1 | 7 4 6
        8 1 7 | 5 6 4 | 2 9 3
        3 6 9 | 1 7 2 | 4 8 5
        5 8 1 | 3 4 6 | 9 2 7
        7 2 4 | 9 5 8 | 6 3 1
        4 5 2 | 6 1 3 | 8 7 9
        6 7 8 | 4 9 5 | 3 1 2
        1 9 3 | 8 2 7 | 5 6 4",
    )
}

fn without(grid: Grid, cells: &[usize]) -> Grid {
    let mut grid = grid;
    for &cell in cells {
        grid[cell] = 0;
    }
    grid
}

/// Some digits on an empty grid, as (cell, digit).
fn sparse(digits: &[(usize, u8)]) -> Grid {
    let mut grid = EMPTY;
    for &(cell, digit) in digits {
        grid[cell] = digit;
    }
    grid
}

fn row_clash() -> Grid {
    sparse(&[(1, 5), (5, 2), (7, 5), (20, 9), (40, 5)])
}

fn col_clash() -> Grid {
    sparse(&[(13, 3), (33, 3), (73, 7), (76, 3)])
}

fn box_clash() -> Grid {
    sparse(&[(0, 8), (30, 8), (40, 1), (50, 8)])
}

fn three_sevens() -> Grid {
    sparse(&[(0, 7), (8, 7), (72, 7)])
}

/// Solved but for three cells, each with one candidate.
fn almost() -> Grid {
    without(solved(), &[12, 50, 77])
}

/// Four cells that could swap two digits either way, so none has one candidate.
fn stuck() -> Grid {
    without(solved(), &[22, 23, 40, 41])
}

/// 1 and 3 fit in the first empty cell, cell 10, but only 3 leads to a solution.
fn guess() -> Grid {
    grid_from(
        "
        2 4 6 | 7 3 9 | 1 5 8
        9 . 5 | 2 8 . | 7 4 6
        8 . 7 | 5 6 . | . 9 3
        3 6 9 | 1 7 2 | 4 8 5
        5 8 1 | 3 . 6 | 9 2 7
        7 2 4 | 9 5 8 | 6 3 1
        4 5 2 | 6 1 3 | 8 7 9
        6 7 8 | 4 9 . | 3 1 .
        1 . 3 | 8 2 7 | 5 6 4",
    )
}

/// No digit fits in the first empty cell, nor in the other one.
fn no_way() -> Grid {
    let mut grid = without(solved(), &[0, 46]);
    grid[1] = 2;
    grid
}

fn swapped() -> Grid {
    let mut grid = solved();
    grid.swap(0, 1);
    grid
}

fn few_gaps() -> Grid {
    without(solved(), &[0, 40, 80])
}

fn row_of(rules: Rules) -> Vec<Check> {
    [0, 8, 9, 40, 80]
        .into_iter()
        .map(|cell| with_cell_numbers(check(format!("row_of({cell})"), move || (rules.row_of)(cell), row_number(cell).to_string())))
        .collect()
}

fn col_of(rules: Rules) -> Vec<Check> {
    [0, 8, 13, 40, 80]
        .into_iter()
        .map(|cell| with_cell_numbers(check(format!("col_of({cell})"), move || (rules.col_of)(cell), col_number(cell).to_string())))
        .collect()
}

fn box_of(rules: Rules) -> Vec<Check> {
    let boxes = draw_with(|cell| box_number(cell).to_string());
    [0, 26, 30, 33, 60]
        .into_iter()
        .map(|cell| {
            with_cell_numbers(check(format!("box_of({cell})"), move || (rules.box_of)(cell), box_number(cell).to_string()))
                .with_context("the box of each cell", boxes.clone())
        })
        .collect()
}

fn set_value(rules: Rules) -> Vec<Check> {
    [(0, 2, "cell 0: empty → 2"), (80, 4, "cell 80: empty → 4"), (1, 0, "cell 1: 4 → empty")]
        .into_iter()
        .map(|(cell, value, expected)| {
            let check =
                Check::new(format!("set_value(grid, {cell}, {value})"), move || (rules.set_value)(puzzle(), cell, value), expected, describe_changes(puzzle()));
            on_grid(check, &puzzle())
        })
        .collect()
}

fn toggle_mark(rules: Rules) -> Vec<Check> {
    let toggle = |marks: Marks, digit: u8, expected: Marks| {
        let call = format!("toggle_mark(vec!{marks:?}, {digit})");
        Check::new(call, move || (rules.toggle_mark)(marks.clone(), digit), describe_digits(&expected), describe_digits)
    };
    vec![toggle(vec![2, 7], 5, vec![2, 5, 7]), toggle(vec![2, 7], 7, vec![2]), toggle(vec![], 9, vec![9])]
}

fn peers(rules: Rules) -> Vec<Check> {
    [0, 40, 80, 15]
        .into_iter()
        .map(|cell| {
            let expected: Vec<usize> = (0..81)
                .filter(|&other| {
                    other != cell
                        && (row_number(other) == row_number(cell) || col_number(other) == col_number(cell) || box_number(other) == box_number(cell))
                })
                .collect();
            Check::new(format!("peers({cell})"), move || (rules.peers)(cell), describe_peers_of(cell)(&expected), describe_peers_of(cell))
        })
        .collect()
}

fn conflicts(rules: Rules) -> Vec<Check> {
    [(row_clash(), vec![1, 7]), (col_clash(), vec![13, 76]), (box_clash(), vec![30, 50]), (three_sevens(), vec![0, 8, 72]), (puzzle(), vec![])]
        .into_iter()
        .map(|(grid, expected)| {
            on_grid(Check::new("conflicts(&grid)", move || (rules.conflicts)(&grid), describe_cells_on(grid)(&expected), describe_cells_on(grid)), &grid)
        })
        .collect()
}

fn candidates(rules: Rules) -> Vec<Check> {
    [(puzzle(), 0, vec![2, 3, 6, 8]), (puzzle(), 39, vec![3]), (puzzle(), 9, vec![1, 2, 3, 6, 9]), (EMPTY, 40, (1..=9).collect())]
        .into_iter()
        .map(|(grid, cell, expected)| {
            let check = Check::new(format!("candidates(&grid, {cell})"), move || (rules.candidates)(&grid, cell), describe_digits(&expected), describe_digits);
            on_grid(check, &grid)
        })
        .collect()
}

fn single_candidate(rules: Rules) -> Vec<Check> {
    [
        (almost(), Some(Single { cell: 12, digit: 2 })),
        (puzzle(), Some(Single { cell: 2, digit: 6 })),
        (stuck(), None),
        (EMPTY, None),
    ]
    .into_iter()
    .map(|(grid, expected)| on_grid(check("single_candidate(&grid)", move || (rules.single_candidate)(&grid), format!("{expected:?}")), &grid))
    .collect()
}

fn is_solved(rules: Rules) -> Vec<Check> {
    [
        (solved(), "a solved grid", true),
        (without(solved(), &[40]), "one empty cell", false),
        (swapped(), "full, with two digits swapped", false),
        (EMPTY, "an empty grid", false),
    ]
    .into_iter()
    .map(|(grid, note, expected)| on_grid(check(format!("is_solved(&grid), {note}"), move || (rules.is_solved)(&grid), expected.to_string()), &grid))
    .collect()
}

fn solve(rules: Rules) -> Vec<Check> {
    [
        (few_gaps(), "three empty cells", Some(solved())),
        (guess(), "where the first guess is wrong", Some(solved())),
        (solved(), "already full", Some(solved())),
        (no_way(), "where nothing fits in the top left cell", None),
    ]
    .into_iter()
    .map(|(grid, note, expected)| {
        let check = Check::new(format!("solve(&grid), {note}"), move || (rules.solve)(&grid), describe_grid(&expected), describe_grid);
        on_grid(check, &grid)
    })
    .collect()
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "row_of",
            file: "step01_row_of.rs",
            goal: "Work out which row a cell is in.",
            hint: "/ on two whole numbers divides and rounds down: 13 / 9 is 1, so cell 13 is in row 1.",
            try_it: "Click a cell, or move around with the arrow keys: its whole row lights up.",
            checks: row_of,
        },
        Step {
            name: "col_of",
            file: "step02_col_of.rs",
            goal: "Work out which column a cell is in.",
            hint: "The % operator gives what is left over after dividing: 13 % 9 is 4, because 13 is one 9 and 4 more.",
            try_it: "Click a cell: its column lights up as well as its row.",
            checks: col_of,
        },
        Step {
            name: "box_of",
            file: "step03_box_of.rs",
            goal: "Work out which 3 × 3 box a cell is in.",
            hint: "row_of(cell) / 3 is the band of boxes, from 0 at the top to 2 at the bottom. col_of(cell) / 3 is the box within the band, from 0 on the left to 2 on the right.",
            try_it: "Click a cell: its box lights up too. Its digit may appear only once in all that light.",
            checks: box_of,
        },
        Step {
            name: "set_value",
            file: "step04_set_value.rs",
            goal: "Write a digit into a copy of the grid.",
            hint: "A Grid is Copy, so grid is a copy already. let mut grid = grid; lets you change it: grid[cell] = value. Then return grid.",
            try_it: "Click an empty cell and type a digit, or click one of the digits beside the grid. Backspace, 0 or Erase empties the cell again. The digits of the puzzle stay put.",
            checks: set_value,
        },
        Step {
            name: "toggle_mark",
            file: "step05_toggle_mark.rs",
            goal: "Add a pencil mark, or take it out if it’s there already.",
            hint: "marks.contains(&digit) tells you whether it’s there. marks.retain(|&mark| mark != digit) keeps every mark but that one, and marks.push(digit) adds it. Both need let mut marks = marks; first.",
            try_it: "Press Pencil (or N), then type digits into an empty cell: they appear small. Type one again to rub it out. Press Pencil again to write big digits.",
            checks: toggle_mark,
        },
        Step {
            name: "peers",
            file: "step06_peers.rs",
            goal: "List the 20 cells that share a row, a column or a box with a cell.",
            hint: "Loop over every cell with for other in 0..81. Push the ones that aren’t cell itself and are in the same row, the same column or the same box: || joins the three tests.",
            try_it: "Press Pencil and mark a 4 in a few empty cells of one row. Then press Pencil again and write a 4 in another cell of that row: the pencilled 4s in its row, column and box disappear.",
            checks: peers,
        },
        Step {
            name: "conflicts",
            file: "step07_conflicts.rs",
            goal: "Find the cells whose digit is repeated in their row, column or box.",
            hint: "Loop over the cells and skip the empty ones. peers(cell).iter().any(|&peer| grid[peer] == grid[cell]) is true when one of the peers has the same digit.",
            try_it: "Write a digit that’s already in the same row, column or box: both turn red and get a red corner. Erase it and the red goes away.",
            checks: conflicts,
        },
        Step {
            name: "candidates",
            file: "step08_candidates.rs",
            goal: "List the digits that none of a cell’s peers holds.",
            hint: "grid[peer] is the digit in a peer. Keep every digit in 1..=9 that none of the peers holds: loop over 1..=9 and push the digit when no peer has it, with .any() or a loop of your own.",
            try_it: "Press Fill marks: every empty cell gets pencil marks for the digits that still fit. A cell with a single mark is a sure thing.",
            checks: candidates,
        },
        Step {
            name: "single_candidate",
            file: "step09_single_candidate.rs",
            goal: "Find the first empty cell where only one digit fits.",
            hint: "In a loop over the cells, skip the ones that aren’t 0 with continue. For the others, let digits = candidates(grid, cell); and if digits.len() == 1, return Some(Single { cell, digit: digits[0] }). After the loop, return None.",
            try_it: "Press Hint: it writes a digit where only one fits, and says where. On Easy, you can press it until the grid is full. The game doesn’t notice yet that it’s solved: that’s the next step.",
            checks: single_candidate,
        },
        Step {
            name: "is_solved",
            file: "step10_is_solved.rs",
            goal: "Tell whether the grid is full and nothing clashes.",
            hint: "grid.contains(&0) tells you whether a cell is still empty, and conflicts(grid).is_empty() whether nothing clashes. ! turns true into false and back, and && joins two tests.",
            try_it: "Finish a puzzle: the clock stops and the game says Solved! On Easy, Hint can finish it for you, but only a puzzle solved without hints counts for Best.",
            checks: is_solved,
        },
        Step {
            name: "solve",
            file: "step11_solve.rs",
            goal: "Fill in the whole grid by trying digits and backtracking.",
            hint: "for digit in candidates(grid, cell) loops over the digits that fit. if let Some(solved) = solve(&next) { return Some(solved); } stops at the first guess that works. If the checks stop with a stack overflow, the function calls itself with the same grid again and again.",
            try_it: "Press Give up: your solver fills in the rest of the puzzle in a flash, even on Hard.",
            checks: solve,
        },
    ]
}
