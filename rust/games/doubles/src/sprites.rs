//! Follows the tiles from one board to the next, so each one can slide to its
//! new square. The steps only deal in numbers; this works out which tile went
//! where, the way the rules say they move.

use std::collections::HashMap;

use crate::model::{Board, Cell, Direction};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Stayed on its square.
    Still,
    /// Moved to another square.
    Slid,
    /// Made by two tiles that met there.
    Merged,
    /// One of those two, under the merged one.
    Gone,
    /// New on the board.
    Added,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sprite {
    /// Stays the same while the tile is on the board.
    pub key: u32,
    pub value: u32,
    pub row: usize,
    pub col: usize,
    pub kind: Kind,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    pub sprites: Vec<Sprite>,
    /// The key for the next new tile.
    pub next_key: u32,
}

fn value_at(board: &Board, cell: Cell) -> u32 {
    board.get(cell.row).and_then(|row| row.get(cell.col)).copied().unwrap_or(0)
}

/// Every tile on the board, all of them new.
pub fn fresh_layout(board: &Board, next_key: u32) -> Layout {
    let mut layout = Layout { sprites: Vec::new(), next_key };
    for (row, line) in board.iter().enumerate() {
        for (col, &value) in line.iter().enumerate() {
            if value > 0 {
                layout.sprites.push(Sprite { key: layout.next_key, value, row, col, kind: Kind::Added });
                layout.next_key += 1;
            }
        }
    }
    layout
}

/// Keeps the tiles that have the same number on the same square; the rest are new.
pub fn match_layout(layout: &Layout, board: &Board) -> Layout {
    let old: HashMap<(usize, usize), &Sprite> =
        layout.sprites.iter().filter(|sprite| sprite.kind != Kind::Gone).map(|sprite| ((sprite.row, sprite.col), sprite)).collect();
    let mut next = Layout { sprites: Vec::new(), next_key: layout.next_key };
    for (row, line) in board.iter().enumerate() {
        for (col, &value) in line.iter().enumerate() {
            if value == 0 {
                continue;
            }
            match old.get(&(row, col)) {
                Some(same) if same.value == value => next.sprites.push(Sprite { kind: Kind::Still, ..**same }),
                _ => {
                    next.sprites.push(Sprite { key: next.next_key, value, row, col, kind: Kind::Added });
                    next.next_key += 1;
                }
            }
        }
    }
    next
}

/// The squares of one line of the board, from the edge the tiles slide to.
pub fn line_of(direction: Direction, index: usize, size: usize) -> Vec<Cell> {
    (0..size)
        .map(|step| {
            let back = size - 1 - step;
            match direction {
                Direction::Left => Cell { row: index, col: step },
                Direction::Right => Cell { row: index, col: back },
                Direction::Up => Cell { row: step, col: index },
                Direction::Down => Cell { row: back, col: index },
            }
        })
        .collect()
}

/// Where the tiles of layout went when they slid direction and made board,
/// with a new tile on added. If the boards don't fit together that way, as
/// with unfinished steps in learning mode, tiles that stayed put keep their
/// place and the rest appear anew.
pub fn move_layout(layout: &Layout, board: &Board, direction: Direction, added: Option<Cell>) -> Layout {
    let size = board.len();
    if board.iter().any(|row| row.len() != size) {
        return match_layout(layout, board);
    }
    let at: HashMap<(usize, usize), &Sprite> =
        layout.sprites.iter().filter(|sprite| sprite.kind != Kind::Gone).map(|sprite| ((sprite.row, sprite.col), sprite)).collect();
    let value_of = |cell: Cell| if added == Some(cell) { 0 } else { value_at(board, cell) };
    let mut next = Layout { sprites: Vec::new(), next_key: layout.next_key };
    for index in 0..size {
        let line = line_of(direction, index, size);
        let found: Vec<&Sprite> = line.iter().filter_map(|cell| at.get(&(cell.row, cell.col)).copied()).collect();
        let mut taken = 0;
        let mut packed = true;
        for &cell in &line {
            let value = value_of(cell);
            if value == 0 {
                packed = false;
                continue;
            }
            let (Some(first), true) = (found.get(taken), packed) else { return match_layout(layout, board) };
            let second = found.get(taken + 1);
            if first.value == value {
                let kind = if (first.row, first.col) == (cell.row, cell.col) { Kind::Still } else { Kind::Slid };
                next.sprites.push(Sprite { row: cell.row, col: cell.col, kind, ..**first });
                taken += 1;
            } else if let Some(second) = second.filter(|second| second.value == first.value && first.value.checked_mul(2) == Some(value)) {
                next.sprites.push(Sprite { row: cell.row, col: cell.col, kind: Kind::Gone, ..**first });
                next.sprites.push(Sprite { row: cell.row, col: cell.col, kind: Kind::Gone, ..**second });
                next.sprites.push(Sprite { key: next.next_key, value, row: cell.row, col: cell.col, kind: Kind::Merged });
                next.next_key += 1;
                taken += 2;
            } else {
                return match_layout(layout, board);
            }
        }
        if taken != found.len() {
            return match_layout(layout, board);
        }
    }
    if let Some(cell) = added {
        let value = value_at(board, cell);
        if value > 0 {
            next.sprites.push(Sprite { key: next.next_key, value, row: cell.row, col: cell.col, kind: Kind::Added });
            next.next_key += 1;
        }
    }
    next
}
