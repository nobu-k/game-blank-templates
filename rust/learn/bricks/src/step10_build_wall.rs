//! Step 10: build the whole wall
//!
//! The game calls this at the start of each level, for the bricks to break.
//! Right now it builds only the top row: the loop goes along the columns and
//! puts a brick in each, BRICK_WIDTH + BRICK_GAP further right every time.
//!
//! Build all BRICK_ROWS rows. Put the loop inside another loop that counts
//! the rows, from 0 up to BRICK_ROWS - 1. Each row is BRICK_HEIGHT + BRICK_GAP
//! further down than the one above it, and its bricks get its `row` number:
//!
//! ```text
//! row 0   [] [] [] [] [] [] [] [] [] []    y: 40.0
//! row 1   [] [] [] [] [] [] [] [] [] []    y: 62.0
//! row 2   [] [] [] [] [] [] [] [] [] []    y: 84.0
//! row 3   [] [] [] [] [] [] [] [] [] []    y: 106.0
//! row 4   [] [] [] [] [] [] [] [] [] []    y: 128.0
//! ```
//!
//! Go row by row from the top, and each row from left to right, the way you
//! read a page: the checks expect the bricks in that order.

use bricks::model::{BRICK_COLS, BRICK_GAP, BRICK_HEIGHT, BRICK_ROWS, BRICK_WIDTH, Brick, WALL_LEFT, WALL_TOP};

pub fn build_wall() -> Vec<Brick> {
    let mut bricks = Vec::new();
    // TODO: build every row, not only the top one.
    for col in 0..BRICK_COLS {
        bricks.push(Brick {
            row: 0,
            x: WALL_LEFT + col as f64 * (BRICK_WIDTH + BRICK_GAP),
            y: WALL_TOP,
            width: BRICK_WIDTH,
            height: BRICK_HEIGHT,
        });
    }
    bricks
}
