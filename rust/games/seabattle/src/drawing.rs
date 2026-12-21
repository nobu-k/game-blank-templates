//! Fleets and shots as text, for tests and for the learner's checks.

use crate::model::{Cell, Direction, SIZE, Ship};

pub const KEY: &str = ".  water
a  a square of ship a (b, c and
   so on for the others)
x  a ship square that was hit
o  a shot that missed";

pub fn ship(col: i32, row: i32, length: i32, direction: Direction) -> Ship {
    Ship { start: Cell { col, row }, length, direction }
}

/// The squares of a ship. Worked out here rather than with game.rs, so that
/// what the checks expect never depends on a learner's code.
pub fn cells_of(ship: &Ship) -> Vec<Cell> {
    let Cell { col, row } = ship.start;
    (0..ship.length)
        .map(|i| match ship.direction {
            Direction::Across => Cell { col: col + i, row },
            Direction::Down => Cell { col, row: row + i },
        })
        .collect()
}

/// The grid with a character for every cell, and numbers along the edges.
pub fn draw_grid(char_at: impl Fn(Cell) -> char) -> String {
    let numbers: Vec<String> = (0..SIZE).map(|number| number.to_string()).collect();
    let mut lines = vec![format!("  {}", numbers.join(" "))];
    for row in 0..SIZE {
        let chars: Vec<String> = (0..SIZE).map(|col| char_at(Cell { col, row }).to_string()).collect();
        lines.push(format!("{row} {}", chars.join(" ")));
    }
    lines.join("\n")
}

/// Draws a fleet and the shots at it, in the characters of KEY, and the
/// marked cells as *.
pub fn draw_sea(fleet: &[Ship], shots: &[Cell], marked: &[Cell]) -> String {
    draw_grid(|cell| {
        if marked.contains(&cell) {
            return '*';
        }
        match fleet.iter().position(|each| cells_of(each).contains(&cell)) {
            None if shots.contains(&cell) => 'o',
            None => '.',
            Some(_) if shots.contains(&cell) => 'x',
            Some(index) => "abcdefghij".chars().nth(index).unwrap_or('?'),
        }
    })
}

/// Draws only where the cells are, as *.
pub fn draw_cells(cells: &[Cell]) -> String {
    draw_grid(|cell| if cells.contains(&cell) { '*' } else { '.' })
}

/// What is wrong with a fleet: overlapping, touching or off the grid.
pub fn fleet_problems(fleet: &[Ship]) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, each) in fleet.iter().enumerate() {
        let cells = cells_of(each);
        if cells.iter().any(|cell| cell.col < 0 || cell.row < 0 || cell.col >= SIZE || cell.row >= SIZE) {
            problems.push(format!("ship {} is off the grid", index + 1));
        }
        for (before, other) in fleet[..index].iter().enumerate() {
            let close = cells_of(other)
                .iter()
                .any(|taken| cells.iter().any(|cell| (cell.col - taken.col).abs() <= 1 && (cell.row - taken.row).abs() <= 1));
            if close {
                problems.push(format!("ships {} and {} touch", before + 1, index + 1));
            }
        }
    }
    problems
}
