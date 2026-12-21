//! Words for squares and lines, for the text under the board.

use crate::model::Line;

const SQUARE_NAMES: [&str; 9] =
    ["top left", "top middle", "top right", "middle left", "center", "middle right", "bottom left", "bottom middle", "bottom right"];

/// Such as "top left" for square 0.
pub fn square_name(square: usize) -> String {
    SQUARE_NAMES.get(square).map(|name| name.to_string()).unwrap_or_else(|| format!("square {}", square + 1))
}

/// Such as "across the top row" for [0, 1, 2].
pub fn line_name(line: Line) -> String {
    let [a, b, _] = line;
    match b - a {
        1 => format!("across the {} row", ["top", "middle", "bottom"][a / 3]),
        3 => format!("down the {} column", ["left", "middle", "right"][a]),
        _ => format!("diagonally from the top {}", if a == 0 { "left" } else { "right" }),
    }
}
