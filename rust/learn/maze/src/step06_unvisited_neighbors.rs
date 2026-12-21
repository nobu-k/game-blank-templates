//! Step 6: where haven't you been?
//!
//! The faint trail shows the squares you've been to. The game keeps it as a
//! grid of true and false, one for each square: `visited[row][col]` is true
//! if you've been there.
//!
//! ```text
//!     visited                     the squares around (1, 1)
//!     [true,  true,  false],      Up     (1, 0)   visited
//!     [false, true,  false],      Right  (2, 1)
//!     [false, false, false],      Down   (1, 2)
//!                                 Left   (0, 1)
//! ```
//!
//! Return a Vec of the squares next to `cell` that are in the maze and not
//! visited. Here that's (2, 1), (1, 2) and (0, 1). Walls don't matter.
//!
//! List them in the order of DIRECTIONS: Up, Right, Down, Left. In step 8
//! you'll pick one from this list at random, and the checks there count on
//! that order.
//!
//! Careful at the edges: the square above row 0 is in row -1, and -1 as usize
//! is a huge number, so `visited[-1 as usize]` panics. Check is_inside first.
//!
//! Right now this returns an empty Vec. Once it works, little arrows next to
//! you point the ways to squares you haven't been to yet.

use maze::model::{Cell, DIRECTIONS, Visited};

use crate::step01_neighbor::neighbor;
use crate::step03_is_inside::is_inside;

pub fn unvisited_neighbors(cell: Cell, visited: &Visited, size: usize) -> Vec<Cell> {
    // TODO: replace this line.
    Vec::new()
}
