//! Mazes that don't come from the steps: one with every wall up, the winding
//! one that learning mode starts out with, and the walk that shows a maze being
//! carved. Also the watch that stops a search that looks at the maze far too
//! often. Nothing here calls game.rs, so step files and checks can use it too.

use crate::model::{Cell, DIRECTIONS, Direction, Maze, START, Walls};

thread_local! {
    /// While a search is watched: how often it has looked at a side of a square, and how often it may.
    static READS: std::cell::Cell<Option<(usize, usize)>> = const { std::cell::Cell::new(None) };
}

/// Counts one look at a side of a square, if a search is being watched.
#[track_caller]
pub(crate) fn count_read() {
    let over = READS.with(|reads| match reads.get() {
        Some((count, limit)) if count >= limit => {
            reads.set(None);
            Some(limit)
        }
        Some((count, limit)) => {
            reads.set(Some((count + 1, limit)));
            None
        }
        None => None,
    });
    if let Some(limit) = over {
        panic!("Stopped: shortest_way looked at the maze more than {limit} times. Does it mark each square as seen when it puts it in the queue?");
    }
}

/// Runs f, counting every look at a side of a square, `walls[direction]`. A
/// search on a maze size squares wide that looks more than 40 × size × size
/// times is going back and forth forever: it stops with a panic, instead of
/// freezing the window.
pub fn watched<T>(size: usize, f: impl FnOnce() -> T) -> T {
    struct Restore(Option<(usize, usize)>);
    impl Drop for Restore {
        fn drop(&mut self) {
            READS.with(|reads| reads.set(self.0));
        }
    }
    let limit = 40 * size.max(1) * size.max(1);
    let _restore = Restore(READS.with(|reads| reads.replace(Some((0, limit)))));
    f()
}

/// A maze size squares wide and high in which every square is closed in.
pub fn closed_maze(size: usize) -> Maze {
    vec![vec![Walls::CLOSED; size]; size]
}

/// One corridor that winds from the start to the bottom: right along the top
/// row, down at its end, left along the next row, down again, and so on.
pub fn winding_maze(size: usize) -> Maze {
    (0..size)
        .map(|row| {
            // Even rows run to the right and turn down at their right end.
            let (start, end) = if row % 2 == 0 { (0, size - 1) } else { (size - 1, 0) };
            (0..size)
                .map(|col| Walls {
                    up: row == 0 || col != start,
                    right: col == size - 1,
                    down: row == size - 1 || col != end,
                    left: col == 0,
                })
                .collect()
        })
        .collect()
}

/// Whether cell is one of the squares of maze. The screen checks this itself,
/// so that a step that isn't finished yet can't make it read outside the maze.
pub fn is_on_maze<T>(grid: &[Vec<T>], cell: Cell) -> bool {
    let (Ok(row), Ok(col)) = (usize::try_from(cell.row), usize::try_from(cell.col)) else { return false };
    grid.get(row).is_some_and(|squares| col < squares.len())
}

/// The square next to cell in direction, for the code here.
pub(crate) fn beside(cell: Cell, direction: Direction) -> Cell {
    match direction {
        Direction::Up => Cell { col: cell.col, row: cell.row - 1 },
        Direction::Right => Cell { col: cell.col + 1, row: cell.row },
        Direction::Down => Cell { col: cell.col, row: cell.row + 1 },
        Direction::Left => Cell { col: cell.col - 1, row: cell.row },
    }
}

/// The squares a digger would go to, one by one, to carve maze depth-first
/// from the start: on through an opening to a square it hasn't been to,
/// picked at random, and back one square where there is none. It ends at the
/// last new square, without the way back from there. Only squares the start
/// leads to are in it.
pub fn carve_walk(maze: &Maze, random: &mut dyn FnMut() -> f64) -> Vec<Cell> {
    if !is_on_maze(maze, START) {
        return Vec::new();
    }
    let mut seen: Vec<Vec<bool>> = maze.iter().map(|squares| vec![false; squares.len()]).collect();
    seen[0][0] = true;
    let mut stack = vec![START];
    let mut walk = vec![START];
    let mut last_new = 0;
    while let Some(&cell) = stack.last() {
        let walls = maze[cell.row as usize][cell.col as usize];
        let ways: Vec<Cell> = DIRECTIONS
            .into_iter()
            .filter(|&direction| !walls.has(direction))
            .map(|direction| beside(cell, direction))
            .filter(|&way| is_on_maze(maze, way) && !seen[way.row as usize][way.col as usize])
            .collect();
        if ways.is_empty() {
            stack.pop();
            if let Some(&back) = stack.last() {
                walk.push(back);
            }
        } else {
            last_new = walk.len();
            let chosen = ways[((random() * ways.len() as f64) as usize).min(ways.len() - 1)];
            seen[chosen.row as usize][chosen.col as usize] = true;
            stack.push(chosen);
            walk.push(chosen);
        }
    }
    walk.truncate(last_new + 1);
    walk
}
