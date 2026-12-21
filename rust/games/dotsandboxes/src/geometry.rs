//! Where lines are, and how the keyboard moves between them.

use crate::model::{Box, Dir, Line, Point};

/// Whether line is one of the lines of a board of size × size boxes.
pub fn on_board(line: Line, size: i32) -> bool {
    let (last_col, last_row) = match line.dir {
        Dir::Across => (size - 1, size),
        Dir::Down => (size, size - 1),
    };
    line.col >= 0 && line.row >= 0 && line.col <= last_col && line.row <= last_row
}

/// The dots at the two ends of a line, as points.
pub fn ends_of(line: Line) -> (Point, Point) {
    let (x, y) = (f64::from(line.col), f64::from(line.row));
    let end = match line.dir {
        Dir::Across => Point { x: x + 1.0, y },
        Dir::Down => Point { x, y: y + 1.0 },
    };
    (Point { x, y }, end)
}

/// Every box of a board, row by row from the top left.
pub fn boxes_for(size: i32) -> Vec<Box> {
    (0..size).flat_map(|row| (0..size).map(move |col| Box { col, row })).collect()
}

/// The four arrow keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrow {
    Left,
    Right,
    Up,
    Down,
}

/// The line an arrow key moves to from line. Left and right go to the next
/// line of the same kind. Up and down go to the closest line in the row of
/// lines above or below: from a line across to a line down, and back. At the
/// edge, line itself.
pub fn line_after_key(line: Line, key: Arrow, size: i32) -> Line {
    let Line { dir, col, row } = line;
    let next = match (key, dir) {
        (Arrow::Left, _) => Line { dir, col: col - 1, row },
        (Arrow::Right, _) => Line { dir, col: col + 1, row },
        (Arrow::Up, Dir::Across) => Line { dir: Dir::Down, col, row: row - 1 },
        (Arrow::Up, Dir::Down) => Line { dir: Dir::Across, col: col.min(size - 1), row },
        (Arrow::Down, Dir::Across) => Line { dir: Dir::Down, col, row },
        (Arrow::Down, Dir::Down) => Line { dir: Dir::Across, col: col.min(size - 1), row: row + 1 },
    };
    if on_board(next, size) { next } else { line }
}
