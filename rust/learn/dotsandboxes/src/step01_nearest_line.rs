//! Step 1: find the line under the pointer
//!
//! The board is a grid of dots. The game measures where the pointer is in
//! boxes, starting from the top left dot: `x` goes to the right and `y` goes
//! down. Here is the top of a board:
//!
//! ```text
//!        x = 0     1     2     3
//!    y = 0   ·     ·     ·     ·
//!
//!        1   ·     ·     ·     ·
//!                     *               * is Point { x: 1.5, y: 1.3 }
//!        2   ·     ·     ·     ·
//! ```
//!
//! A line is a Line such as `Line { dir: Dir::Across, col: 1, row: 2 }`. It
//! starts at the dot in column `col` and row `row`, and goes across to the
//! dot on its right (Dir::Across), or down to the dot below it (Dir::Down).
//!
//! Return the line closest to `point`. Only two lines can be the closest:
//!
//!   1. The closest line across is in the row of dots nearest to y, so its
//!      row is `point.y.round()`. It starts at the dot to the left of the
//!      point, so its col is `point.x.floor()`.
//!   2. The closest line down is in the column of dots nearest to x: its col
//!      is `point.x.round()` and its row `point.y.floor()`.
//!   3. The point is `(y - row).abs()` away from the line across, where
//!      `row` is that line's row. And it's `(x - col).abs()` away from the
//!      line down, where `col` is that line's col.
//!   4. Return the closer line. If both are equally close, the line across.
//!
//! The point's x and y are f64, numbers with a point, but a line's col and
//! row are i32, whole numbers. `point.x.floor() as i32` turns one into the
//! other, and `f64::from(row)` turns it back.
//!
//! For the point * above, the line across is
//! `Line { dir: Dir::Across, col: 1, row: 1 }`, 0.3 away. The line down is
//! `Line { dir: Dir::Down, col: 2, row: 1 }`, 0.5 away. So the answer is
//! the line across.
//!
//! Right now this always returns the top left line, wherever you point.

use dotsandboxes::model::{Dir, Line, Point};

pub fn nearest_line(point: Point) -> Line {
    // TODO: replace this line.
    Line { dir: Dir::Across, col: 0, row: 0 }
}
