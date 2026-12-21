//! Step 9: show the way
//!
//! The Show way button draws the way from where you are to the exit. Return
//! the squares along the shortest way from `start` to `end`, both included,
//! in order. If walls shut `end` off, return an empty Vec.
//!
//! Right now this returns only start and end, so the way goes in a straight
//! line, right through the walls.
//!
//! A search that tries every way one step long, then every way two steps
//! long, and so on, finds the shortest one first. It's called breadth-first
//! search. It keeps the ways still to try in a Vec, and takes them from the
//! front while it adds new ones at the end. A Vec used like that is called a
//! queue. One way to do it:
//!
//! ```text
//! 1. Make a grid of the squares you've seen, as in step 8, and mark start
//!    as seen. The maze is maze.len() squares wide.
//! 2. Make the queue. Each way in it is a Vec of squares, and at first
//!    there's only the way that has just start: let mut queue = vec![vec![start]];
//! 3. Go through the queue from the front, with a number i that counts up:
//!        let mut i = 0;
//!        while i < queue.len() {
//!            let way = queue[i].clone();
//!            ...
//!            i += 1;
//!        }
//!    It's fine that the queue grows while you go. For each way in it:
//!      - Its last square is where it got to: way[way.len() - 1]
//!      - If that's end, you've found it: return way.
//!      - Otherwise, for each direction you can step in from there, if the
//!        square there hasn't been seen yet: mark it as seen, and put a
//!        longer way at the end of the queue:
//!            let mut longer = way.clone();
//!            longer.push(square);
//!            queue.push(longer);
//! 4. After the loop, nothing got to end: return Vec::new().
//! ```
//!
//! Marking squares as seen when they go in the queue keeps the search from
//! going back and forth forever. Every square goes in the queue at most once,
//! so the loop never needs more than size * size rounds. To be safe, also
//! stop there: `while i < queue.len() && i < size * size`. A loop that never
//! ends freezes the window.

use maze::model::{Cell, DIRECTIONS, Maze};

use crate::step01_neighbor::neighbor;
use crate::step04_can_step::can_step;

pub fn shortest_way(maze: &Maze, start: Cell, end: Cell) -> Vec<Cell> {
    // TODO: replace this line.
    vec![start, end]
}
