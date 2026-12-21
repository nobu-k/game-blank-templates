//! Words for dots, lines and counts, for the text under the board.

use crate::geometry::ends_of;
use crate::model::{Line, Player, Point};

const COLUMNS: &str = "ABCDEFGH";

/// Dots are named like on a map: A1 is the top left one, B1 the one beside it.
pub fn dot_name(point: Point) -> String {
    let column = usize::try_from(point.x as i64).ok().and_then(|x| COLUMNS.chars().nth(x)).unwrap_or('?');
    format!("{column}{}", point.y as i64 + 1)
}

/// Such as "A1 to B1" for the top left line across.
pub fn line_name(line: Line) -> String {
    let (from, to) = ends_of(line);
    format!("{} to {}", dot_name(from), dot_name(to))
}

/// Such as "1 box" or "3 boxes".
pub fn box_count(count: usize) -> String {
    kit::ui::count_as(count, "box", "boxes")
}

pub fn player_name(player: Player) -> &'static str {
    match player {
        Player::Blue => "Blue",
        Player::Red => "Red",
    }
}
