//! The logic of Maze as small functions, in the order in which the exercises
//! in learn/maze build them up. Each is the solution to one exercise.

use crate::mazes::closed_maze;
use crate::model::{Cell, DIRECTIONS, Direction, Maze, START, Visited};

/// The square next to cell in direction, in the maze or not.
pub fn neighbor(cell: Cell, direction: Direction) -> Cell {
    match direction {
        Direction::Up => Cell { col: cell.col, row: cell.row - 1 },
        Direction::Right => Cell { col: cell.col + 1, row: cell.row },
        Direction::Down => Cell { col: cell.col, row: cell.row + 1 },
        Direction::Left => Cell { col: cell.col - 1, row: cell.row },
    }
}

/// The direction from start to end, or None if end isn't right next to it.
pub fn direction_to(start: Cell, end: Cell) -> Option<Direction> {
    DIRECTIONS.into_iter().find(|&direction| neighbor(start, direction) == end)
}

/// Whether cell is a square of a maze size squares wide and high.
pub fn is_inside(cell: Cell, size: usize) -> bool {
    let size = size as i32;
    cell.col >= 0 && cell.col < size && cell.row >= 0 && cell.row < size
}

/// Whether you can step out of cell in direction: no wall is in the way.
pub fn can_step(maze: &Maze, cell: Cell, direction: Direction) -> bool {
    !maze[cell.row as usize][cell.col as usize][direction]
}

/// Whether cell is the exit: the bottom-right square.
pub fn is_at_exit(cell: Cell, size: usize) -> bool {
    let last = size as i32 - 1;
    cell.col == last && cell.row == last
}

/// The squares next to cell that are in the maze and not visited, in the order of DIRECTIONS.
pub fn unvisited_neighbors(cell: Cell, visited: &Visited, size: usize) -> Vec<Cell> {
    let mut found = Vec::new();
    for direction in DIRECTIONS {
        let square = neighbor(cell, direction);
        if is_inside(square, size) && !visited[square.row as usize][square.col as usize] {
            found.push(square);
        }
    }
    found
}

/// The maze without the wall between a and b, on both sides. The same maze if
/// they aren't neighbors. It owns maze, so it may change it.
pub fn remove_wall(mut maze: Maze, a: Cell, b: Cell) -> Maze {
    let Some(direction) = direction_to(a, b) else { return maze };
    maze[a.row as usize][a.col as usize][direction] = false;
    maze[b.row as usize][b.col as usize][direction.opposite()] = false;
    maze
}

/// A new maze size squares wide and high, carved depth-first from the start,
/// so there is exactly one way between any two squares.
pub fn carve_maze(size: usize, random: &mut dyn FnMut() -> f64) -> Maze {
    let mut maze = closed_maze(size);
    let mut visited = vec![vec![false; size]; size];
    visited[START.row as usize][START.col as usize] = true;
    let mut stack = vec![START];
    for _ in 0..2 * size * size {
        let Some(&cell) = stack.last() else { break };
        let neighbors = unvisited_neighbors(cell, &visited, size);
        if neighbors.is_empty() {
            stack.pop();
        } else {
            let chosen = neighbors[(random() * neighbors.len() as f64) as usize];
            maze = remove_wall(maze, cell, chosen);
            visited[chosen.row as usize][chosen.col as usize] = true;
            stack.push(chosen);
        }
    }
    maze
}

/// The shortest way from start to end: the squares along it, both ends
/// included. Empty if walls shut end off. It searches breadth-first: every way
/// one step long, then every way two steps long, and so on.
pub fn shortest_way(maze: &Maze, start: Cell, end: Cell) -> Vec<Cell> {
    let size = maze.len();
    let mut seen = vec![vec![false; size]; size];
    seen[start.row as usize][start.col as usize] = true;
    let mut queue = vec![vec![start]];
    let mut i = 0;
    while i < queue.len() && i < size * size {
        let way = queue[i].clone();
        let cell = way[way.len() - 1];
        if cell == end {
            return way;
        }
        for direction in DIRECTIONS {
            let square = neighbor(cell, direction);
            if can_step(maze, cell, direction) && !seen[square.row as usize][square.col as usize] {
                seen[square.row as usize][square.col as usize] = true;
                let mut longer = way.clone();
                longer.push(square);
                queue.push(longer);
            }
        }
        i += 1;
    }
    Vec::new()
}
