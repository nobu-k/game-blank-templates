//! Step 1: list the squares of a ship
//!
//! A ship looks like this one:
//!
//! ```text
//! Ship { start: Cell { col: 2, row: 3 }, length: 3, direction: Direction::Across }
//! ```
//!
//! start is its left end, or its top end if its direction is Direction::Down.
//! Return a Vec of every square the ship covers, from the start onwards. This
//! one covers three squares in row 3:
//!
//! ```text
//!            col 2   col 3   col 4
//!   row 3:     #       #       #
//!
//!   [Cell { col: 2, row: 3 }, Cell { col: 3, row: 3 }, Cell { col: 4, row: 3 }]
//! ```
//!
//! A ship that goes down keeps its column, and its row goes up by one with
//! each square instead. Row 0 is at the top of the grid, so higher rows are
//! further down.
//!
//! ship.start, ship.length and ship.direction are its parts, and
//! ship.start.col and ship.start.row the column and row of its start. They
//! are all i32, so you can add them up.
//!
//! Right now you only get the start, so every ship is one square long. Try
//! to place yours: your carrier is a rowing boat.

use seabattle::model::{Cell, Direction, Ship};

pub fn ship_cells(ship: Ship) -> Vec<Cell> {
    // TODO: replace this line.
    vec![ship.start]
}
