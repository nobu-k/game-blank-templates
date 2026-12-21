//! Step 4: walls stop you
//!
//! Each square of the maze knows which of its four sides have a wall. The
//! square in column col of row row is `maze[row][col]` (the row first!), a
//! `Walls`, and `walls[direction]` is true where that side has a wall. This
//! square is open only to the right:
//!
//! ```text
//!     +---+
//!     |
//!     +---+
//! ```
//!
//! Its `walls[Direction::Right]` is false, and the other three are true.
//!
//! Return true if you can step out of `cell` in `direction`, because there's
//! no wall on that side of it, and false if there is one.
//!
//! Positions in a Vec are usize, so turn the cell's numbers into them:
//! `maze[cell.row as usize][cell.col as usize]`. The edge of the maze has
//! walls all around, so you don't need is_inside here.
//!
//! Right now this always says yes, so you walk straight through walls.

use maze::model::{Cell, Direction, Maze};

pub fn can_step(maze: &Maze, cell: Cell, direction: Direction) -> bool {
    // TODO: replace this line.
    true
}
