//! Step 7: knock down a wall
//!
//! Every new maze starts with every wall up, and is carved out by knocking
//! walls down. A wall between two squares belongs to both of them: it's the
//! right side of the one on the left, and the left side of the one on the
//! right. So knocking it down changes two squares:
//!
//! ```text
//!     +---+---+          +---+---+
//!     | a | b |   --->   | a   b |      remove_wall(maze, a, b)
//!     +---+---+          +---+---+
//! ```
//!
//! Return the maze without the wall between `a` and `b`. They can be next to
//! each other in any direction. If they aren't next to each other, return the
//! maze as it is.
//!
//! The function owns `maze` (it says `mut maze: Maze`, not `&Maze`), so it
//! may change it and give it back. These help:
//!
//!   - `direction_to(a, b)` from step 2 is the side of a with the wall, and
//!     `direction.opposite()` the side of b: `Direction::Right.opposite()`
//!     is `Direction::Left`.
//!   - `maze[a.row as usize][a.col as usize][direction] = false;` knocks down
//!     the wall on that side of a.
//!   - `let Some(direction) = direction_to(a, b) else { return maze };` gets
//!     the direction out of the Option, and returns early when it's None.
//!
//! Right now this returns the maze unchanged. Watch a new maze being carved:
//! the digger goes all over it, but the walls stay up until the very end.

use maze::model::{Cell, Direction, Maze};

use crate::step02_direction_to::direction_to;

pub fn remove_wall(mut maze: Maze, a: Cell, b: Cell) -> Maze {
    // TODO: replace this line.
    maze
}
