//! The logic of SameGame as small functions, in the order in which the
//! exercises in learn/samegame build them up. Each is the solution to one exercise.

use crate::model::{Board, Cell, Column, GameState, Tile};

/// A random color number from 0 up to, but not including, colors.
/// random is from 0 up to, but not including, 1.
pub fn random_color(colors: u8, random: f64) -> u8 {
    (random * colors as f64) as u8
}

pub fn tile_at(board: &Board, cell: Cell) -> Option<Tile> {
    if cell.col < 0 || cell.row < 0 {
        return None;
    }
    board.get(cell.col as usize)?.get(cell.row as usize).copied()
}

/// The column without tiles. Any tiles above them end up further down.
pub fn remove_from_column(column: &[Tile], tiles: &[Tile]) -> Column {
    column.iter().filter(|tile| !tiles.contains(tile)).copied().collect()
}

/// The four cells that share an edge with this one, on the board or not.
pub fn neighbors_of(cell: Cell) -> Vec<Cell> {
    let Cell { col, row } = cell;
    vec![Cell { col: col - 1, row }, Cell { col: col + 1, row }, Cell { col, row: row - 1 }, Cell { col, row: row + 1 }]
}

/// The neighbors whose tile has the same color as the tile at cell.
pub fn matching_neighbors(board: &Board, cell: Cell) -> Vec<Cell> {
    let Some(tile) = tile_at(board, cell) else { return Vec::new() };
    neighbors_of(cell)
        .into_iter()
        .filter(|neighbor| tile_at(board, *neighbor).is_some_and(|other| other.color == tile.color))
        .collect()
}

/// Every tile connected by color to the one at start, itself included.
pub fn group_at(board: &Board, start: Cell) -> Vec<Tile> {
    let mut group = Vec::new();
    visit(board, start, &mut group);
    group
}

fn visit(board: &Board, cell: Cell, group: &mut Vec<Tile>) {
    let Some(tile) = tile_at(board, cell) else { return };
    if group.contains(&tile) {
        return;
    }
    group.push(tile);
    for neighbor in matching_neighbors(board, cell) {
        visit(board, neighbor, group);
    }
}

pub fn is_removable(group: &[Tile]) -> bool {
    group.len() >= 2
}

/// The board without its empty columns, so the rest close up to the left.
pub fn close_gaps(mut board: Board) -> Board {
    board.retain(|column| !column.is_empty());
    board
}

pub fn count_tiles(board: &Board) -> usize {
    board.iter().map(Vec::len).sum()
}

/// Points for removing a group of size tiles.
pub fn group_score(size: usize) -> u32 {
    (size.saturating_sub(2) as u32).pow(2)
}

/// Whether any two neighbors still match.
pub fn has_moves(board: &Board) -> bool {
    board.iter().enumerate().any(|(col, column)| {
        (0..column.len()).any(|row| !matching_neighbors(board, Cell { col: col as i32, row: row as i32 }).is_empty())
    })
}

/// The closest cell with a tile, looking sideways first and then down.
pub fn clamp_cell(board: &Board, cell: Cell) -> Cell {
    if board.is_empty() {
        return Cell { col: 0, row: 0 };
    }
    let col = cell.col.clamp(0, board.len() as i32 - 1);
    let height = board[col as usize].len() as i32;
    Cell { col, row: cell.row.clamp(0, (height - 1).max(0)) }
}

/// The state one turn earlier, or the same state if there is none.
pub fn undo(mut state: GameState) -> GameState {
    if let Some(turn) = state.past.pop() {
        state.present = turn;
    }
    state
}
