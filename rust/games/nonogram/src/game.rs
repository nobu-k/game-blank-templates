//! The rules of Nonogram as small functions, in the order in which the steps
//! in learn/nonogram build them up. Each is the solution to one step.

use crate::model::{Cell, Clue, Clues, FILL_CHANCE, Grid, Line, Mark};

/// The mark at cell, or Empty for a cell off the grid.
pub fn cell_at(grid: &Grid, cell: Cell) -> Mark {
    if cell.row < 0 || cell.col < 0 {
        return Mark::Empty;
    }
    grid.get(cell.row as usize).and_then(|line| line.get(cell.col as usize)).copied().unwrap_or(Mark::Empty)
}

/// What a click makes of a mark: empty, filled, crossed out, empty again.
pub fn next_mark(mark: Mark) -> Mark {
    match mark {
        Mark::Empty => Mark::Filled,
        Mark::Filled => Mark::Crossed,
        Mark::Crossed => Mark::Empty,
    }
}

/// The marks of one row, from left to right.
pub fn row_of(grid: &Grid, row: usize) -> Line {
    grid[row].clone()
}

/// The marks of one column, from top to bottom.
pub fn column_of(grid: &Grid, col: usize) -> Line {
    grid.iter().map(|line| line[col]).collect()
}

/// The lengths of the runs of filled squares in a line, in order.
pub fn runs_of(line: &[Mark]) -> Clue {
    let mut runs = Vec::new();
    let mut run = 0;
    for mark in line {
        if *mark == Mark::Filled {
            run += 1;
        } else if run > 0 {
            runs.push(run);
            run = 0;
        }
    }
    if run > 0 {
        runs.push(run);
    }
    runs
}

/// Whether the filled squares of a line make exactly the runs of its clue.
pub fn line_done(line: &[Mark], clue: &[usize]) -> bool {
    runs_of(line) == clue
}

/// Whether every row and every column matches its clue.
pub fn is_solved(grid: &Grid, clues: &Clues) -> bool {
    clues.rows.iter().enumerate().all(|(row, clue)| line_done(&row_of(grid, row), clue))
        && clues.columns.iter().enumerate().all(|(col, clue)| line_done(&column_of(grid, col), clue))
}

/// The cells of a straight line from one cell to another. It stays in the row
/// of from if to is further sideways than up or down, and in its column if not.
pub fn paint_line(from: Cell, to: Cell) -> Vec<Cell> {
    if (to.col - from.col).abs() >= (to.row - from.row).abs() {
        (from.col.min(to.col)..=from.col.max(to.col)).map(|col| Cell { col, row: from.row }).collect()
    } else {
        (from.row.min(to.row)..=from.row.max(to.row)).map(|row| Cell { col: from.col, row }).collect()
    }
}

/// A grid of random squares, each filled with a chance of FILL_CHANCE.
pub fn random_picture(size: usize, random: &mut dyn FnMut() -> f64) -> Grid {
    (0..size).map(|_| (0..size).map(|_| if random() < FILL_CHANCE { Mark::Filled } else { Mark::Empty }).collect()).collect()
}
