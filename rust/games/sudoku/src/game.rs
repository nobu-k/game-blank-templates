//! The logic of Sudoku as small functions, in the order in which the
//! exercises in learn/sudoku build them up. Each is the solution to one exercise.

use crate::model::{Grid, Marks, Single};

/// The row of a cell, from 0 at the top to 8 at the bottom.
pub fn row_of(cell: usize) -> usize {
    cell / 9
}

/// The column of a cell, from 0 on the left to 8 on the right.
pub fn col_of(cell: usize) -> usize {
    cell % 9
}

/// The 3 × 3 box of a cell, numbered row by row like the cells: 0 1 2, 3 4 5, 6 7 8.
pub fn box_of(cell: usize) -> usize {
    row_of(cell) / 3 * 3 + col_of(cell) / 3
}

/// The grid with value in cell. A 0 empties the cell. A Grid is Copy, so this
/// gets a copy of the caller's grid, and may change it.
pub fn set_value(grid: Grid, cell: usize, value: u8) -> Grid {
    let mut grid = grid;
    grid[cell] = value;
    grid
}

/// The pencil marks with digit added, or taken out if it's there already.
/// It owns marks, and may change them.
pub fn toggle_mark(marks: Marks, digit: u8) -> Marks {
    let mut marks = marks;
    if marks.contains(&digit) {
        marks.retain(|&mark| mark != digit);
    } else {
        marks.push(digit);
    }
    marks
}

/// The 20 other cells in the same row, column or box.
pub fn peers(cell: usize) -> Vec<usize> {
    let mut result = Vec::new();
    for other in 0..81 {
        if other != cell && (row_of(other) == row_of(cell) || col_of(other) == col_of(cell) || box_of(other) == box_of(cell)) {
            result.push(other);
        }
    }
    result
}

/// Every cell whose digit is also in one of its peers.
pub fn conflicts(grid: &Grid) -> Vec<usize> {
    let mut result = Vec::new();
    for (cell, &digit) in grid.iter().enumerate() {
        if digit != 0 && peers(cell).iter().any(|&peer| grid[peer] == digit) {
            result.push(cell);
        }
    }
    result
}

/// The digits from 1 to 9 that none of the cell's peers holds.
pub fn candidates(grid: &Grid, cell: usize) -> Vec<u8> {
    let taken: Vec<u8> = peers(cell).iter().map(|&peer| grid[peer]).collect();
    (1..=9).filter(|digit| !taken.contains(digit)).collect()
}

/// The first empty cell where only one digit fits, with that digit, or None.
pub fn single_candidate(grid: &Grid) -> Option<Single> {
    for (cell, &digit) in grid.iter().enumerate() {
        if digit != 0 {
            continue;
        }
        let digits = candidates(grid, cell);
        if digits.len() == 1 {
            return Some(Single { cell, digit: digits[0] });
        }
    }
    None
}

/// Whether every cell has a digit and none of them clashes.
pub fn is_solved(grid: &Grid) -> bool {
    !grid.contains(&0) && conflicts(grid).is_empty()
}

/// The grid with every empty cell filled in so that nothing clashes, or None
/// if that can't be done. Tries each digit that fits in the first empty cell,
/// and goes back to try the next one when a guess leads to a dead end.
pub fn solve(grid: &Grid) -> Option<Grid> {
    let Some(cell) = grid.iter().position(|&digit| digit == 0) else {
        return Some(*grid);
    };
    for digit in candidates(grid, cell) {
        let next = set_value(*grid, cell, digit);
        if let Some(solved) = solve(&next) {
            return Some(solved);
        }
    }
    None
}
