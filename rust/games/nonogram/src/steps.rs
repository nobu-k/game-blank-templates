//! The steps of Nonogram, in order, with the checks that tell when each one works.

use std::cell::Cell as Shared;
use std::rc::Rc;

use kit::checks::{Check, Step};

use crate::Rules;
use crate::grids::{KEY, draw, draw_line, grid_from, line_from};
use crate::model::{Cell, Clue, Clues, Grid, Line, Mark};

const MARKS: &str = "
# . x
. # #
. . #";

const LINES: &str = "
# # . x
. # . .
x . # #
# . . #";

/// Shows the grid a check is about, and what its symbols mean.
fn on_grid(check: Check, drawing: &str) -> Check {
    check.with_context("grid (row 0 is the top row)", draw(&grid_from(drawing))).with_context("key", KEY)
}

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

fn describe_mark(mark: &Mark) -> String {
    format!("Mark::{mark:?}")
}

#[allow(clippy::ptr_arg)] // Check::new hands the describer a &Vec, so it can't take a slice.
fn describe_line(line: &Line) -> String {
    if line.is_empty() { "an empty Vec".to_owned() } else { draw_line(line) }
}

#[allow(clippy::ptr_arg)]
fn describe_grid(grid: &Grid) -> String {
    if grid.is_empty() { "an empty Vec".to_owned() } else { draw(grid) }
}

/// Draws a 5 × 5 corner of the grid with symbol(col, row) in each square.
fn draw_corner(symbol: impl Fn(i32, i32) -> char) -> String {
    (0..5).map(|row| (0..5).map(|col| symbol(col, row).to_string()).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n")
}

/// The cells in a Vec as #, and how many there are.
#[allow(clippy::ptr_arg)]
fn describe_cells(cells: &Vec<Cell>) -> String {
    let outside = cells.iter().filter(|cell| !(0..5).contains(&cell.col) || !(0..5).contains(&cell.row)).count();
    let not_drawn = if outside > 0 { format!(", {outside} not drawn") } else { String::new() };
    let corner = draw_corner(|col, row| if cells.contains(&cell(col, row)) { '#' } else { '.' });
    format!("{corner}\n({} in the Vec{not_drawn})", cells.len())
}

fn describe_clue(clue: &Clue) -> String {
    if clue.is_empty() { "0".to_owned() } else { clue.iter().map(usize::to_string).collect::<Vec<_>>().join(" ") }
}

fn describe_clues(clues: &Clues) -> String {
    let rows: Vec<String> = clues.rows.iter().map(describe_clue).collect();
    let columns: Vec<String> = clues.columns.iter().map(describe_clue).collect();
    format!("rows: {}\ncolumns: {}", rows.join(" | "), columns.join(" | "))
}

/// A 3 × 3 picture's clues, to compare grids with.
fn clues_3() -> Clues {
    Clues { rows: vec![vec![2], vec![1], vec![3]], columns: vec![vec![1, 1], vec![3], vec![1]] }
}

/// The clues of two squares on a diagonal, which fit either diagonal.
fn diagonal() -> Clues {
    Clues { rows: vec![vec![1], vec![1]], columns: vec![vec![1], vec![1]] }
}

fn cell_at(rules: Rules) -> Vec<Check> {
    [(0, 0, Mark::Filled), (2, 0, Mark::Crossed), (2, 1, Mark::Filled), (0, 3, Mark::Empty), (-1, 0, Mark::Empty), (3, 1, Mark::Empty)]
        .into_iter()
        .map(|(col, row, expected)| {
            let call = format!("cell_at(&grid, Cell {{ col: {col}, row: {row} }})");
            on_grid(Check::new(call, move || (rules.cell_at)(&grid_from(MARKS), cell(col, row)), describe_mark(&expected), describe_mark), MARKS)
        })
        .collect()
}

fn next_mark(rules: Rules) -> Vec<Check> {
    [(Mark::Empty, Mark::Filled), (Mark::Filled, Mark::Crossed), (Mark::Crossed, Mark::Empty)]
        .into_iter()
        .map(|(mark, next)| Check::new(format!("next_mark(Mark::{mark:?})"), move || (rules.next_mark)(mark), describe_mark(&next), describe_mark))
        .collect()
}

fn row_of(rules: Rules) -> Vec<Check> {
    [0, 2, 3]
        .into_iter()
        .map(|row| {
            let expected = draw_line(&grid_from(LINES)[row]);
            on_grid(Check::new(format!("row_of(&grid, {row})"), move || (rules.row_of)(&grid_from(LINES), row), expected, describe_line), LINES)
        })
        .collect()
}

fn column_of(rules: Rules) -> Vec<Check> {
    [(0, "# . x #"), (1, "# # . ."), (3, "x . # #")]
        .into_iter()
        .map(|(col, expected)| {
            on_grid(Check::new(format!("column_of(&grid, {col})"), move || (rules.column_of)(&grid_from(LINES), col), expected, describe_line), LINES)
        })
        .collect()
}

fn runs_of(rules: Rules) -> Vec<Check> {
    let cases: [(&str, &[usize]); 5] = [("# # . #", &[2, 1]), (". . # #", &[2]), ("# x # # .", &[1, 2]), (". x . .", &[]), ("# # # # #", &[5])];
    cases
        .into_iter()
        .map(|(drawing, expected)| {
            kit::checks::check(format!("runs_of(&line) for {drawing}"), move || (rules.runs_of)(&line_from(drawing)), format!("{expected:?}"))
                .with_context("line", drawing)
                .with_context("key", KEY)
        })
        .collect()
}

fn line_done(rules: Rules) -> Vec<Check> {
    let cases: [(&str, &'static [usize], bool); 5] = [
        ("# # . # .", &[2, 1], true),
        ("# . # # .", &[2, 1], false),
        ("# # # x #", &[3], false),
        ("# . . . .", &[1, 1], false),
        (". x . x", &[], true),
    ];
    cases
        .into_iter()
        .map(|(drawing, clue, expected)| {
            let call = format!("line_done(&line, &{clue:?}) for {drawing}");
            kit::checks::check(call, move || (rules.line_done)(&line_from(drawing), clue), expected.to_string())
                .with_context("line", drawing)
                .with_context("key", KEY)
        })
        .collect()
}

fn is_solved(rules: Rules) -> Vec<Check> {
    let on = |note: &str, drawing: &'static str, clues: Clues, expected: bool| {
        let shown = describe_clues(&clues);
        let check = kit::checks::check(format!("is_solved(&grid, &clues), {note}"), move || (rules.is_solved)(&grid_from(drawing), &clues), expected.to_string());
        on_grid(check, drawing).with_context("clues", shown)
    };
    vec![
        on("solved, with crosses", "# # x\nx # x\n# # #", clues_3(), true),
        on("a square missing", "# # .\n. . .\n# # #", clues_3(), false),
        on("rows right, columns not", ". # #\n. # .\n# # #", clues_3(), false),
        on("columns right, rows not", "# # #\n. # .\n# # .", clues_3(), false),
        on("with another answer that fits", ". #\n# .", diagonal(), true),
    ]
}

fn paint_line(rules: Rules) -> Vec<Check> {
    let line = |from: Cell, to: Cell, expected: &str| {
        let call = format!("paint_line(Cell {{ col: {}, row: {} }}, Cell {{ col: {}, row: {} }})", from.col, from.row, to.col, to.row);
        let corner = draw_corner(|col, row| if cell(col, row) == from { 'F' } else if cell(col, row) == to { 'T' } else { '.' });
        Check::new(call, move || (rules.paint_line)(from, to), expected, describe_cells).with_context("F is from, T is to", corner)
    };
    vec![
        line(cell(1, 1), cell(3, 1), ". . . . .\n. # # # .\n. . . . .\n. . . . .\n. . . . .\n(3 in the Vec)"),
        line(cell(3, 2), cell(0, 2), ". . . . .\n. . . . .\n# # # # .\n. . . . .\n. . . . .\n(4 in the Vec)"),
        line(cell(2, 4), cell(3, 1), ". . . . .\n. . # . .\n. . # . .\n. . # . .\n. . # . .\n(4 in the Vec)"),
        line(cell(0, 0), cell(4, 1), "# # # # #\n. . . . .\n. . . . .\n. . . . .\n. . . . .\n(5 in the Vec)"),
        line(cell(2, 2), cell(2, 2), ". . . . .\n. . . . .\n. . # . .\n. . . . .\n. . . . .\n(1 in the Vec)")
            .with_context("note", "F and T are the same cell"),
    ]
}

fn random_picture(rules: Rules) -> Vec<Check> {
    // A check with its own random(), giving values over and over.
    let make = |size: usize, values: &'static [f64], expected: &str| {
        let gives: Vec<String> = values.iter().cycle().take(if values.len() > 3 { values.len() } else { values.len() * 2 }).map(|value| format!("{value:?}")).collect();
        let about = if values.len() > 1 { format!("{}, …", gives.join(", ")) } else { format!("{:?}", values[0]) };
        let run = move || {
            let next = Rc::new(Shared::new(0));
            let mut random = move || {
                let value = values[next.get() % values.len()];
                next.set(next.get() + 1);
                value
            };
            (rules.random_picture)(size, &mut random)
        };
        Check::new(format!("random_picture({size}, &mut random), where random() gives {about}"), run, expected, describe_grid).with_context("key", KEY)
    };
    vec![
        make(3, &[0.0], "# # #\n# # #\n# # #"),
        make(2, &[0.6], ". .\n. ."),
        make(2, &[0.1, 0.7, 0.5, 0.65], "# .\n# ."),
        make(4, &[0.2, 0.8, 0.5], "# . # #\n. # # .\n# # . #\n# . # #"),
    ]
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "cell_at",
            file: "step01_cell_at.rs",
            goal: "Find the mark in a square of the grid.",
            hint: "If cell.row or cell.col is below 0, return Mark::Empty. If not, grid.get(cell.row as usize) gives Some(line) or None, and line.get(cell.col as usize) does the same for the mark. With match or if let, return the mark you find (*mark), and Mark::Empty if there is none.",
            try_it: "Click some squares: they fill in. Filled squares that touch join up. Clicking again does nothing yet, but right-clicking crosses a square out.",
            checks: cell_at,
        },
        Step {
            name: "next_mark",
            file: "step02_next_mark.rs",
            goal: "Go round from empty to filled to crossed out, and back to empty.",
            hint: "A match with an arm for each mark: Mark::Empty => Mark::Filled, then one for Mark::Filled and one for Mark::Crossed.",
            try_it: "Click a square a few times: filled, crossed out, empty, and round again. Right-click goes straight to a cross.",
            checks: next_mark,
        },
        Step {
            name: "row_of",
            file: "step03_row_of.rs",
            goal: "Take one row out of the grid.",
            hint: "The grid is a Vec of rows, so grid[row] is the row. It belongs to the grid, so return a copy of it: grid[row].clone().",
            try_it: "Numbers appear beside the rows. For now, each one counts the filled squares in that row of the hidden picture.",
            checks: row_of,
        },
        Step {
            name: "column_of",
            file: "step04_column_of.rs",
            goal: "Take one column out of the grid.",
            hint: "Make an empty Vec, then for line in grid goes through the rows: push line[col] for each. Or in one go: grid.iter().map(|line| line[col]).collect().",
            try_it: "Numbers appear above the columns too. Each square now has a number for its row and one for its column. Can you fill in the picture?",
            checks: column_of,
        },
        Step {
            name: "runs_of",
            file: "step05_runs_of.rs",
            goal: "List the lengths of the runs of filled squares in a line.",
            hint: "Follow the plan at the top of the file. If [2, 1] comes out as [2], the last run is missing: that’s point 3. If you get [0, 2, 0, 1], push only runs that are more than 0.",
            try_it: "The numbers are real clues now: 2 1 means a run of 2 filled squares, then at least one gap, then a run of 1. This is a nonogram! Try a 10 × 10 picture.",
            checks: runs_of,
        },
        Step {
            name: "line_done",
            file: "step06_line_done.rs",
            goal: "Tell whether the runs of a line match its clue.",
            hint: "runs_of(line) gives a Vec, and clue is a slice of numbers. == compares them number by number, so runs_of(line) == clue is true or false, and you can return that.",
            try_it: "Fill a row so it matches its numbers: they turn grey. Add a square too many and they light up again.",
            checks: line_done,
        },
        Step {
            name: "is_solved",
            file: "step07_is_solved.rs",
            goal: "Tell whether every row and every column matches its clue.",
            hint: "for (row, clue) in clues.rows.iter().enumerate() goes through the rows’ clues, with the row number. If !line_done(&row_of(grid, row), clue), return false. Do the same for the columns, and return true after both loops.",
            try_it: "Solve a picture: it appears in color and the clock stops. The game keeps your best time for each size.",
            checks: is_solved,
        },
        Step {
            name: "paint_line",
            file: "step08_paint_line.rs",
            goal: "List the cells of a straight line from one cell to another.",
            hint: "If (to.col - from.col).abs() >= (to.row - from.row).abs(), loop with for col in from.col.min(to.col)..=from.col.max(to.col) and push Cell { col, row: from.row } for each. If not, do the same with the rows.",
            try_it: "Press on a square and drag along its row or column: every square on the way gets the same mark. Drag from a filled square to clear or cross out a line.",
            checks: paint_line,
        },
        Step {
            name: "random_picture",
            file: "step09_random_picture.rs",
            goal: "Make a grid of random filled and empty squares.",
            hint: "Two for loops, one inside the other: for each row, make a Vec, push size marks onto it, one for each random() call, then push the row onto the grid. if random() < FILL_CHANCE { Mark::Filled } else { Mark::Empty } picks the mark.",
            try_it: "Pick Random: every New game is a puzzle nobody has seen before. Some fit more than one picture, and then any of them counts.",
            checks: random_picture,
        },
    ]
}
