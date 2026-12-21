//! Step 7: hit a brick
//!
//! `bricks` is the list of bricks still standing. Return the index of the
//! first brick in the list that the ball touches, in `Some`: `Some(0)` for the
//! first brick, `Some(1)` for the second, and so on. Return `None` if it
//! touches none. The game then breaks that brick.
//!
//! `brick.rect()` is the rectangle a brick fills, the kind your `overlaps`
//! takes.
//!
//! Right now this always returns `None`, so the ball flies through the
//! bricks as if they weren't there.

use bricks::model::{Ball, Brick};

use crate::step05_overlaps::overlaps;

pub fn hit_brick(ball: Ball, bricks: &[Brick]) -> Option<usize> {
    // TODO: replace this line.
    None
}
