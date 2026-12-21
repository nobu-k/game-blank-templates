//! The logic of Flood as small functions, in the order in which the
//! exercises in learn/flood build them up. Each is the solution to one exercise.

use crate::model::{Board, COLORS, CORNER, Cell};

/// The color of the square at cell, a number from 0 to 5.
pub fn color_at(board: &Board, cell: Cell) -> u8 {
    board[cell.row][cell.col]
}

/// The up to four cells that share an edge with this one on a size × size board.
pub fn neighbors_of(cell: Cell, size: usize) -> Vec<Cell> {
    let Cell { col, row } = cell;
    let mut neighbors = Vec::new();
    if col > 0 {
        neighbors.push(Cell { col: col - 1, row });
    }
    if col + 1 < size {
        neighbors.push(Cell { col: col + 1, row });
    }
    if row > 0 {
        neighbors.push(Cell { col, row: row - 1 });
    }
    if row + 1 < size {
        neighbors.push(Cell { col, row: row + 1 });
    }
    neighbors
}

/// The board with every cell in cells painted color. The board is yours to
/// change and give back.
pub fn recolor(board: Board, cells: &[Cell], color: u8) -> Board {
    let mut board = board;
    for cell in cells {
        board[cell.row][cell.col] = color;
    }
    board
}

/// The player's region: the top-left square and every square that can be
/// reached from it through neighbors of the same color.
pub fn region(board: &Board) -> Vec<Cell> {
    let mut cells = Vec::new();
    visit(board, CORNER, color_at(board, CORNER), &mut cells);
    cells
}

fn visit(board: &Board, cell: Cell, color: u8, cells: &mut Vec<Cell>) {
    if color_at(board, cell) != color {
        return;
    }
    if cells.contains(&cell) {
        return;
    }
    cells.push(cell);
    for neighbor in neighbors_of(cell, board.len()) {
        visit(board, neighbor, color, cells);
    }
}

/// Whether every square has the same color: then the game is won.
pub fn is_one_color(board: &Board) -> bool {
    let corner = color_at(board, CORNER);
    board.iter().flatten().all(|&color| color == corner)
}

pub fn moves_left(moves: u32, limit: u32) -> u32 {
    limit - moves
}

/// How many squares the region would have after picking color.
pub fn region_size_after(board: &Board, color: u8) -> usize {
    region(&recolor(board.clone(), &region(board), color)).len()
}

/// The color that grows the region the most. On a tie, the lowest number.
pub fn best_color(board: &Board) -> u8 {
    let mut best = 0;
    let mut best_size = region_size_after(board, 0);
    for color in 1..COLORS {
        let size = region_size_after(board, color);
        if size > best_size {
            best = color;
            best_size = size;
        }
    }
    best
}

/// A size × size board of random colors, filled row by row from the top.
/// Each call of random gives a number from 0 up to, but not including, 1.
pub fn random_board(size: usize, colors: u8, random: &mut dyn FnMut() -> f64) -> Board {
    let mut board = Vec::new();
    for _ in 0..size {
        let mut squares = Vec::new();
        for _ in 0..size {
            squares.push((random() * f64::from(colors)) as u8);
        }
        board.push(squares);
    }
    board
}
