//! Mazes as text, for the checks in learn/maze and the tests. maze_from reads a
//! drawing such as this one, and draw_maze makes one:
//!
//! ```text
//! +---+---+
//! |       |
//! +   +---+
//! |       |
//! +---+---+
//! ```
//!
//! A wall that only one of its two squares has is drawn as ?.

use crate::model::{Cell, Direction, Maze, Visited, Walls};

pub fn maze_from(drawing: &str) -> Maze {
    let lines: Vec<Vec<char>> = drawing.lines().map(str::trim).filter(|line| !line.is_empty()).map(|line| line.chars().collect()).collect();
    let rows = (lines.len() - 1) / 2;
    let cols = (lines[0].len() - 1) / 4;
    let at = |line: usize, index: usize| lines[line].get(index).copied().unwrap_or(' ');
    (0..rows)
        .map(|row| {
            (0..cols)
                .map(|col| Walls {
                    up: at(row * 2, col * 4 + 2) == '-',
                    right: at(row * 2 + 1, col * 4 + 4) == '|',
                    down: at(row * 2 + 2, col * 4 + 2) == '-',
                    left: at(row * 2 + 1, col * 4) == '|',
                })
                .collect()
        })
        .collect()
}

/// A side of the square at row and col, or None if there's no such square.
pub(crate) fn side(maze: &Maze, row: i64, col: i64, direction: Direction) -> Option<bool> {
    let (Ok(row), Ok(col)) = (usize::try_from(row), usize::try_from(col)) else { return None };
    maze.get(row)?.get(col).map(|walls| walls.has(direction))
}

/// Whether a wall shows between two squares: both have it, neither, or only one.
fn wall(a: Option<bool>, b: Option<bool>, marks: [&'static str; 3]) -> &'static str {
    let [both, none, one] = marks;
    match (a, b) {
        (Some(side), None) | (None, Some(side)) => {
            if side {
                both
            } else {
                none
            }
        }
        (None, None) => none,
        (Some(a), Some(b)) => {
            if a && b {
                both
            } else if a || b {
                one
            } else {
                none
            }
        }
    }
}

/// A mark of one or two characters, centered in the three of a square.
fn in_square(mark: &str) -> String {
    let padded = format!("{mark:>2} ");
    padded.chars().take(3).collect()
}

pub fn draw_maze(maze: &Maze) -> String {
    draw_maze_marked(maze, |_| String::new())
}

/// The maze as text, with mark(cell) in each square.
pub fn draw_maze_marked(maze: &Maze, mark: impl Fn(Cell) -> String) -> String {
    let cols = maze.iter().map(Vec::len).max().unwrap_or(0) as i64;
    let rows = maze.len() as i64;
    let mut lines = Vec::new();
    for row in 0..=rows {
        let mut between = String::from("+");
        for col in 0..cols {
            between += wall(side(maze, row - 1, col, Direction::Down), side(maze, row, col, Direction::Up), ["---", "   ", " ? "]);
            between += "+";
        }
        lines.push(between);
        if row == rows {
            break;
        }
        let mut squares = String::new();
        for col in 0..=cols {
            squares += wall(side(maze, row, col - 1, Direction::Right), side(maze, row, col, Direction::Left), ["|", " ", "?"]);
            if col < cols {
                squares += &in_square(&mark(Cell { col: col as i32, row: row as i32 }));
            }
        }
        lines.push(squares);
    }
    lines.join("\n")
}

/// A visited grid from rows of x (visited) and . (not).
pub fn visited_from(drawing: &str) -> Visited {
    drawing.lines().filter(|line| !line.trim().is_empty()).map(|line| line.split_whitespace().map(|mark| mark == "x").collect()).collect()
}

/// A visited grid as rows of x and ., with mark(cell) where it gives one.
pub fn draw_visited(visited: &Visited, mark: impl Fn(Cell) -> Option<String>) -> String {
    visited
        .iter()
        .enumerate()
        .map(|(row, squares)| {
            squares
                .iter()
                .enumerate()
                .map(|(col, &is_visited)| {
                    mark(Cell { col: col as i32, row: row as i32 }).unwrap_or_else(|| if is_visited { "x" } else { "." }.to_owned())
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}
