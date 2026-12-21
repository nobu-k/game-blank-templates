//! The logic of Falling Blocks as small functions, in the order in which the
//! exercises in learn/blocks build them up. Each is the solution to one exercise.

use crate::model::{COLS, Cell, Draw, Piece, ROWS, SHAPES, Shape, Well};

/// The piece moved dx columns to the right and dy rows down.
pub fn move_piece(piece: Piece, dx: i32, dy: i32) -> Piece {
    Piece {
        col: piece.col + dx,
        row: piece.row + dy,
        ..piece
    }
}

/// The cells of the well that the piece's four blocks are on.
pub fn cells_of(piece: Piece) -> Vec<Cell> {
    piece
        .blocks
        .iter()
        .map(|block| Cell {
            col: piece.col + block.col,
            row: piece.row + block.row,
        })
        .collect()
}

/// Whether every one of cells is inside the well and empty.
pub fn fits(well: &Well, cells: &[Cell]) -> bool {
    cells.iter().all(|cell| {
        cell.col >= 0
            && cell.col < COLS
            && cell.row >= 0
            && cell.row < ROWS
            && well[cell.row as usize][cell.col as usize].is_none()
    })
}

/// The well with the piece's blocks in it, each marked with its shape. It owns
/// the well, so it may change it and give it back.
pub fn lock_piece(mut well: Well, piece: Piece) -> Well {
    for cell in cells_of(piece) {
        well[cell.row as usize][cell.col as usize] = Some(piece.shape);
    }
    well
}

/// How many rows the piece can fall before it lands.
pub fn drop_distance(well: &Well, piece: Piece) -> i32 {
    let mut distance = 0;
    while distance < ROWS && fits(well, &cells_of(move_piece(piece, 0, distance + 1))) {
        distance += 1;
    }
    distance
}

/// The piece turned a quarter turn clockwise in its box.
pub fn rotate(piece: Piece) -> Piece {
    let size = piece.shape.box_size();
    Piece {
        blocks: piece.blocks.map(|block| Cell {
            col: size - 1 - block.row,
            row: block.col,
        }),
        ..piece
    }
}

/// Where a piece that was just turned can go: where it is, or else one or two
/// columns to the side. None if none of those places fits.
pub fn wall_kick(well: &Well, piece: Piece) -> Option<Piece> {
    for dx in [0, -1, 1, -2, 2] {
        let moved = move_piece(piece, dx, 0);
        if fits(well, &cells_of(moved)) {
            return Some(moved);
        }
    }
    None
}

/// The numbers of the rows that have no empty square, from the top down.
pub fn full_rows(well: &Well) -> Vec<usize> {
    let mut full = Vec::new();
    for (index, row) in well.iter().enumerate() {
        if row.iter().all(|square| square.is_some()) {
            full.push(index);
        }
    }
    full
}

/// The well without rows, and with as many empty rows on top instead.
pub fn clear_rows(well: Well, rows: &[usize]) -> Well {
    let total = well.len();
    let kept: Well = well
        .into_iter()
        .enumerate()
        .filter(|(index, _)| !rows.contains(index))
        .map(|(_, row)| row)
        .collect();
    let mut cleared: Well = vec![vec![None; COLS as usize]; total - kept.len()];
    cleared.extend(kept);
    cleared
}

/// Points for clearing lines rows at once at level.
pub fn score_for(lines: u32, level: u32) -> u32 {
    100 * lines * lines * level
}

/// How many rows a second pieces fall at level.
pub fn speed_for(level: u32) -> f64 {
    (1.0 + (level as f64 - 1.0) / 2.0).min(10.0)
}

/// The next shape, picked at random from the shapes left in bag, and the bag
/// without it. An empty bag is filled with all seven shapes first. random is
/// from 0 up to, but not including, 1.
pub fn next_from_bag(bag: &[Shape], random: f64) -> Draw {
    let shapes: &[Shape] = if bag.is_empty() { &SHAPES } else { bag };
    let index = (random * shapes.len() as f64) as usize;
    let mut rest = shapes.to_vec();
    let shape = rest.remove(index);
    Draw { shape, bag: rest }
}
