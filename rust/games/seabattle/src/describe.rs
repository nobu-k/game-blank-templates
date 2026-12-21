//! Words for squares and ships, for the text under the grids.

use crate::model::{Cell, FLEET, SHIP_NAMES, Ship};

pub const COLUMN_NAMES: [&str; 10] = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"];

/// Such as "C4" for Cell { col: 2, row: 3 }: the column's letter, then the row.
pub fn cell_name(cell: Cell) -> String {
    let letter = usize::try_from(cell.col).ok().and_then(|col| COLUMN_NAMES.get(col)).unwrap_or(&"?");
    format!("{letter}{}", cell.row + 1)
}

/// The name of the ship at this place in a fleet, such as "carrier".
pub fn ship_name(index: usize) -> &'static str {
    SHIP_NAMES.get(index).copied().unwrap_or("ship")
}

/// The name of a ship in its fleet.
pub fn name_of(fleet: &[Ship], ship: Ship) -> &'static str {
    fleet.iter().position(|each| *each == ship).map_or("ship", ship_name)
}

/// Such as "carrier (5 squares)".
pub fn ship_with_length(index: usize) -> String {
    format!("{} ({} squares)", ship_name(index), FLEET.get(index).copied().unwrap_or(0))
}
