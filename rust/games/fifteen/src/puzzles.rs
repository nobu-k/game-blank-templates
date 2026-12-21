//! Puzzles as text, for tests and for the learner's checks.

use crate::model::Tiles;

/// Reads a puzzle from a drawing that looks like the screen, one row per
/// line, with . for the gap.
pub fn puzzle_from(drawing: &str) -> Tiles {
    drawing.split_whitespace().map(|tile| if tile == "." { 0 } else { tile.parse().expect("a number or .") }).collect()
}

/// Draws a puzzle the way puzzle_from reads it.
pub fn draw(tiles: &[u8], size: usize) -> String {
    let width = (size * size - 1).to_string().len();
    tiles
        .chunks(size.max(1))
        .map(|row| {
            row.iter()
                .map(|&tile| format!("{:>width$}", if tile == 0 { ".".to_owned() } else { tile.to_string() }))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether tiles holds every number from 0 up to its length once.
pub fn is_complete(tiles: &[u8]) -> bool {
    let mut sorted = tiles.to_vec();
    sorted.sort();
    sorted.iter().enumerate().all(|(index, &tile)| tile as usize == index)
}

/// Whether slides can put the tiles in order. Half of all orders can't be
/// solved: it depends on how many pairs of tiles are the wrong way round, and,
/// in puzzles with an even size, on the row of the gap.
pub fn is_solvable(tiles: &[u8], size: usize) -> bool {
    let numbers: Vec<u8> = tiles.iter().copied().filter(|&tile| tile != 0).collect();
    let mut swapped = 0;
    for (index, tile) in numbers.iter().enumerate() {
        swapped += numbers[index + 1..].iter().filter(|later| *later < tile).count();
    }
    if size % 2 == 1 {
        return swapped % 2 == 0;
    }
    let gap_row = tiles.iter().position(|&tile| tile == 0).unwrap_or(0) / size;
    (swapped + gap_row) % 2 == 1
}
