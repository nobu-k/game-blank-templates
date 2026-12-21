//! The logic of the 15 Puzzle as small functions, in the order in which the
//! exercises in learn/fifteen build them up. Each is the solution to one exercise.

use crate::model::{Cell, Direction, Tiles};

/// The row and column of the place index in a puzzle size tiles wide.
pub fn cell_of(index: usize, size: usize) -> Cell {
    Cell { row: (index / size) as i32, col: (index % size) as i32 }
}

/// The index of the gap, which the list stores as a 0.
pub fn find_gap(tiles: &[u8]) -> usize {
    tiles.iter().position(|&tile| tile == 0).unwrap_or(0)
}

/// The tiles with the one at index and the gap swapped, wherever they are.
/// It owns tiles, so it may change them and give them back.
pub fn slide(mut tiles: Tiles, index: usize) -> Tiles {
    let gap = find_gap(&tiles);
    tiles[gap] = tiles[index];
    tiles[index] = 0;
    tiles
}

/// Whether the tile at index is right next to the gap, not diagonally.
pub fn can_slide(tiles: &[u8], index: usize, size: usize) -> bool {
    let tile = cell_of(index, size);
    let gap = cell_of(find_gap(tiles), size);
    (tile.row - gap.row).abs() + (tile.col - gap.col).abs() == 1
}

/// Whole seconds as minutes and seconds, such as 1:05.
pub fn format_time(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Whether the tiles are in order: 1 first, and the gap last.
pub fn is_solved(tiles: &[u8]) -> bool {
    let last = tiles.len().saturating_sub(1);
    tiles[..last].iter().enumerate().all(|(index, &tile)| tile as usize == index + 1)
}

/// The tiles after moves random slides. Every slide can be undone, so the
/// puzzle can always be solved. random gives a number from 0 up to 1 each time.
pub fn shuffle(tiles: Tiles, moves: usize, size: usize, random: &mut dyn FnMut() -> f64) -> Tiles {
    let mut result = tiles;
    for _ in 0..moves {
        let choices: Vec<usize> = (0..result.len()).filter(|&index| can_slide(&result, index, size)).collect();
        let pick = choices[(random() * choices.len() as f64) as usize];
        result = slide(result, pick);
    }
    result
}

/// The index of the tile that an arrow key slides into the gap: the one on the
/// other side of the gap from where the arrow points. None if there is none.
pub fn tile_for_arrow(tiles: &[u8], direction: Direction, size: usize) -> Option<usize> {
    let gap = cell_of(find_gap(tiles), size);
    let row = gap.row - direction.row;
    let col = gap.col - direction.col;
    let size = size as i32;
    if row < 0 || row >= size || col < 0 || col >= size {
        return None;
    }
    Some((row * size + col) as usize)
}

/// The tiles after a click on the one at index. If it's in the gap's row or
/// column, it slides towards the gap along with every tile in between.
pub fn slide_line(tiles: Tiles, index: usize, size: usize) -> Tiles {
    let gap = cell_of(find_gap(&tiles), size);
    let tile = cell_of(index, size);
    if gap.row != tile.row && gap.col != tile.col {
        return tiles;
    }
    let direction = Direction { row: (gap.row - tile.row).signum(), col: (gap.col - tile.col).signum() };
    let distance = (gap.row - tile.row).abs() + (gap.col - tile.col).abs();
    let mut result = tiles;
    for _ in 0..distance {
        if let Some(next) = tile_for_arrow(&result, direction, size) {
            result = slide(result, next);
        }
    }
    result
}
