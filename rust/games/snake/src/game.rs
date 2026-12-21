//! The logic of Snake as small functions, in the order in which the exercises
//! in learn/snake build them up. Each is the solution to one exercise.

use crate::model::{COLS, Cell, Direction, ROWS};

/// The cell next to cell in direction, on the board or not.
pub fn next_cell(cell: Cell, direction: Direction) -> Cell {
    let Cell { col, row } = cell;
    match direction {
        Direction::Up => Cell { col, row: row - 1 },
        Direction::Down => Cell { col, row: row + 1 },
        Direction::Left => Cell { col: col - 1, row },
        Direction::Right => Cell { col: col + 1, row },
    }
}

/// The snake one cell further on: a new head in front, and no tail.
pub fn move_snake(snake: &[Cell], direction: Direction) -> Vec<Cell> {
    let mut moved = vec![next_cell(snake[0], direction)];
    moved.extend_from_slice(&snake[..snake.len() - 1]);
    moved
}

/// The way to go after asking for requested. The snake can't turn back.
pub fn turn(current: Direction, requested: Direction) -> Direction {
    let opposite = match current {
        Direction::Up => Direction::Down,
        Direction::Down => Direction::Up,
        Direction::Left => Direction::Right,
        Direction::Right => Direction::Left,
    };
    if requested == opposite { current } else { requested }
}

/// Whether cell is off the board, so a head there has hit a wall.
pub fn hits_wall(cell: Cell) -> bool {
    cell.col < 0 || cell.col >= COLS || cell.row < 0 || cell.row >= ROWS
}

/// Whether a and b are the same cell.
pub fn same_cell(a: Cell, b: Cell) -> bool {
    a.col == b.col && a.row == b.row
}

/// A random cell the snake isn't on, or None if it fills the board.
/// random is from 0 up to, but not including, 1.
pub fn random_free_cell(snake: &[Cell], random: f64) -> Option<Cell> {
    let mut free = Vec::new();
    for row in 0..ROWS {
        for col in 0..COLS {
            let cell = Cell { col, row };
            if !snake.iter().any(|&part| same_cell(part, cell)) {
                free.push(cell);
            }
        }
    }
    free.get((random * free.len() as f64) as usize).copied()
}

/// The snake after one move. On the food it keeps its tail, so it grows.
pub fn move_or_grow(snake: &[Cell], direction: Direction, food: Cell) -> Vec<Cell> {
    let head = next_cell(snake[0], direction);
    if same_cell(head, food) {
        let mut grown = vec![head];
        grown.extend_from_slice(snake);
        grown
    } else {
        move_snake(snake, direction)
    }
}

/// Whether the head is on the same cell as another part of the snake.
pub fn hits_itself(snake: &[Cell]) -> bool {
    let Some((&head, body)) = snake.split_first() else { return false };
    body.iter().any(|&part| same_cell(part, head))
}

/// How many cells a second a snake of length cells moves.
pub fn speed_for(length: usize) -> f64 {
    (4.0 + length as f64 / 3.0).min(12.0)
}
