//! The steps of Maze, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{draw_maze, draw_maze_marked, draw_visited, maze_from, side, visited_from};
use crate::mazes::watched;
use crate::model::{Cell, Direction, Maze, START};

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

/// One square per line, in the order they come in.
fn describe_cells(cells: &[Cell]) -> String {
    if cells.is_empty() {
        return "an empty Vec".into();
    }
    cells.iter().map(|cell| format!("{cell:?}")).collect::<Vec<_>>().join("\n")
}

fn list(cells: &[Cell]) -> String {
    cells.iter().map(|cell| format!("{cell:?}")).collect::<Vec<_>>().join(", ")
}

/// Marks some squares of a drawing with a letter.
fn marking(marks: Vec<(Cell, &'static str)>) -> impl Fn(Cell) -> String {
    move |cell| marks.iter().find(|(each, _)| *each == cell).map_or(String::new(), |(_, mark)| (*mark).to_owned())
}

/// The same drawing as draw_maze makes, with its indentation taken off.
fn tidy(drawing: &str) -> String {
    draw_maze(&maze_from(drawing))
}

/// A check with the maze it's about, marked.
fn with_maze(check: Check, drawing: &str, marks: Vec<(Cell, &'static str)>, notes: &str) -> Check {
    let label = if notes.is_empty() { "maze".to_owned() } else { format!("maze ({notes})") };
    check.with_context(label, draw_maze_marked(&maze_from(drawing), marking(marks)))
}

/// How a maze comes out, with a word about the walls only one side has.
fn describe_maze(maze: &Maze) -> String {
    let drawing = draw_maze(maze);
    if drawing.contains('?') { format!("{drawing}\n(? is a wall that only one of its two squares has)") } else { drawing }
}

/// A random that gives these numbers, one after the other, again and again.
fn numbers(values: &'static [f64]) -> impl FnMut() -> f64 {
    let mut next = 0;
    move || {
        let value = values[next % values.len()];
        next += 1;
        value
    }
}

/// random, but a carving that calls it far too often stops with a panic,
/// where one without a limit would never end.
fn limited(mut random: impl FnMut() -> f64, size: usize) -> impl FnMut() -> f64 {
    let limit = 4 * size * size;
    let mut calls = 0;
    move || {
        calls += 1;
        if calls > limit {
            panic!("Stopped: random() was called more than {limit} times. Does carve_maze mark every square it carves to as visited?");
        }
        random()
    }
}

/// How many openings a maze has between its squares, and how many squares can
/// be reached from the start. A maze with exactly one way between any two
/// squares has one opening fewer than it has squares, and reaches them all.
fn describe_shape(maze: &Maze) -> String {
    let size = maze.len();
    let (mut openings, mut one_sided) = (0, 0);
    for (row, squares) in maze.iter().enumerate() {
        for col in 0..squares.len() {
            let (row, col) = (row as i64, col as i64);
            for (direction, back, (other_col, other_row)) in [(Direction::Right, Direction::Left, (col + 1, row)), (Direction::Down, Direction::Up, (col, row + 1))] {
                let Some(theirs) = side(maze, other_row, other_col, back) else { continue };
                let ours = side(maze, row, col, direction);
                if ours != Some(theirs) {
                    one_sided += 1;
                } else if !theirs {
                    openings += 1;
                }
            }
        }
    }
    let mut seen = vec![START];
    let mut index = 0;
    while index < seen.len() {
        let here = seen[index];
        index += 1;
        for (direction, back, (dx, dy)) in [
            (Direction::Up, Direction::Down, (0, -1)),
            (Direction::Right, Direction::Left, (1, 0)),
            (Direction::Down, Direction::Up, (0, 1)),
            (Direction::Left, Direction::Right, (-1, 0)),
        ] {
            let next = cell(here.col + dx, here.row + dy);
            let open = |at: Cell, way: Direction| side(maze, i64::from(at.row), i64::from(at.col), way) == Some(false);
            if !seen.contains(&next) && open(here, direction) && open(next, back) {
                seen.push(next);
            }
        }
    }
    let mut lines = vec![format!("{openings} openings between squares"), format!("{} of {} squares reached from the start", seen.len(), size * size)];
    if one_sided > 0 {
        lines.push(format!("{one_sided} walls on one side only"));
    }
    lines.join("\n")
}

/// A way as numbers on the maze, from 0 where it starts.
fn describe_way_on(drawing: &'static str) -> impl Fn(&Vec<Cell>) -> String {
    move |way| {
        let maze = maze_from(drawing);
        // A square that comes up twice shows the number it got last.
        let number_at = |at: Cell| way.iter().rposition(|each| *each == at).map_or(String::new(), |index| (index % 100).to_string());
        let size = maze.len() as i32;
        let outside: Vec<Cell> = way.iter().copied().filter(|each| !(0..size).contains(&each.col) || !(0..size).contains(&each.row)).collect();
        let mut lines = vec![draw_maze_marked(&maze, number_at), format!("({})", kit::ui::count(way.len(), "square"))];
        if !outside.is_empty() {
            lines.push(format!("outside the maze: {}", list(&outside)));
        }
        lines.join("\n")
    }
}

const OPEN: &str = "
    +---+---+---+
    |       |   |
    +---+   +   +
    |       |   |
    +   +---+   +
    |           |
    +---+---+---+
";

const HALF_CARVED: &str = "
    +---+---+---+
    |       |   |
    +---+---+   +
    |   |   |   |
    +---+---+---+
    |   |   |   |
    +---+---+---+
";

/// A way round a closed square in the middle.
const RING: &str = "
    +---+---+---+
    |           |
    +   +---+   +
    |   |   |   |
    +   +---+   +
    |           |
    +---+---+---+
";

const WINDING: &str = "
    +---+---+---+---+
    |               |
    +---+---+---+   +
    |               |
    +   +---+---+---+
    |               |
    +---+---+---+   +
    |               |
    +---+---+---+---+
";

fn neighbor_checks(rules: Rules) -> Vec<Check> {
    let following = |from: Cell, direction: Direction, expected: Cell| {
        check(format!("neighbor({from:?}, Direction::{direction:?})"), move || (rules.neighbor)(from, direction), format!("{expected:?}"))
    };
    vec![
        following(cell(3, 2), Direction::Up, cell(3, 1)),
        following(cell(3, 2), Direction::Right, cell(4, 2)),
        following(cell(3, 2), Direction::Down, cell(3, 3)),
        following(cell(0, 0), Direction::Left, cell(-1, 0)),
    ]
}

fn direction_to_checks(rules: Rules) -> Vec<Check> {
    let start = cell(2, 2);
    let around = [cell(2, 1), cell(3, 2), cell(2, 3), cell(1, 2)];
    let away = |end: Cell, place: &str| check(format!("direction_to({start:?}, {end:?}), {place}"), move || (rules.direction_to)(start, end), "None");
    vec![
        Check::new(
            format!("direction_to({start:?}, end) for each square around it: {}", list(&around)),
            move || around.map(|end| (rules.direction_to)(start, end)),
            "Some(Up), Some(Right), Some(Down), Some(Left)",
            |results: &[Option<Direction>; 4]| results.iter().map(|result| format!("{result:?}")).collect::<Vec<_>>().join(", "),
        ),
        away(cell(3, 3), "which is diagonal"),
        away(cell(2, 4), "which is two squares away"),
        away(cell(2, 2), "which is the same square"),
    ]
}

fn is_inside_checks(rules: Rules) -> Vec<Check> {
    let corners = [cell(0, 0), cell(4, 0), cell(0, 4), cell(4, 4)];
    let outside = |at: Cell, place: &str| check(format!("is_inside({at:?}, 5), {place}"), move || (rules.is_inside)(at, 5), "false");
    vec![
        Check::new(
            format!("is_inside(cell, 5) for each corner: {}", list(&corners)),
            move || corners.map(|at| (rules.is_inside)(at, 5)),
            "true, true, true, true",
            |results: &[bool; 4]| results.iter().map(bool::to_string).collect::<Vec<_>>().join(", "),
        ),
        outside(cell(5, 2), "right of the maze"),
        outside(cell(2, 5), "below the maze"),
        outside(cell(-1, 4), "left of the maze"),
        outside(cell(2, -1), "above the maze"),
    ]
}

fn can_step_checks(rules: Rules) -> Vec<Check> {
    let step = |at: Cell, direction: Direction, expected: bool| {
        let call = format!("can_step(&maze, {at:?}, Direction::{direction:?})");
        with_maze(check(call, move || (rules.can_step)(&maze_from(OPEN), at, direction), expected.to_string()), OPEN, vec![(at, "@")], "@ is the square")
    };
    vec![
        step(cell(0, 0), Direction::Right, true),
        step(cell(0, 0), Direction::Down, false),
        step(cell(2, 0), Direction::Down, true),
        step(cell(1, 1), Direction::Right, false),
        step(cell(0, 0), Direction::Up, false),
    ]
}

fn is_at_exit_checks(rules: Rules) -> Vec<Check> {
    [(cell(7, 7), 8, true), (cell(0, 0), 8, false), (cell(7, 0), 8, false), (cell(0, 7), 8, false), (cell(13, 13), 14, true)]
        .into_iter()
        .map(|(at, size, expected)| check(format!("is_at_exit({at:?}, {size})"), move || (rules.is_at_exit)(at, size), expected.to_string()))
        .collect()
}

fn unvisited_neighbors_checks(rules: Rules) -> Vec<Check> {
    const SOME: &str = "
        x x .
        . x .
        . . .
    ";
    const NONE: &str = "
        . . .
        . . .
        . . .
    ";
    const EVERY: &str = "
        x x x
        x x x
        x x x
    ";
    let find = |at: Cell, drawing: &'static str, expected: &[Cell], place: &str| {
        Check::new(
            format!("unvisited_neighbors({at:?}, &visited, 3), where {place}"),
            move || (rules.unvisited_neighbors)(at, &visited_from(drawing), 3),
            describe_cells(expected),
            |cells: &Vec<Cell>| describe_cells(cells),
        )
        .with_context("visited (x is visited, @ is the square)", draw_visited(&visited_from(drawing), |each| (each == at).then(|| "@".to_owned())))
    };
    vec![
        find(cell(1, 1), SOME, &[cell(2, 1), cell(1, 2), cell(0, 1)], "the square above is visited"),
        find(cell(0, 0), NONE, &[cell(1, 0), cell(0, 1)], "it’s the top-left corner"),
        find(cell(2, 2), NONE, &[cell(2, 1), cell(1, 2)], "it’s the bottom-right corner"),
        find(cell(1, 1), EVERY, &[], "every square is visited"),
    ]
}

fn remove_wall_checks(rules: Rules) -> Vec<Check> {
    let knock = |a: Cell, b: Cell, expected: &str, place: &str| {
        let check = Check::new(format!("remove_wall(maze, {a:?}, {b:?}){place}"), move || (rules.remove_wall)(maze_from(HALF_CARVED), a, b), tidy(expected), describe_maze);
        with_maze(check, HALF_CARVED, vec![(a, "a"), (b, "b")], "a and b are the squares")
    };
    vec![
        knock(
            cell(0, 1),
            cell(1, 1),
            "
            +---+---+---+
            |       |   |
            +---+---+   +
            |       |   |
            +---+---+---+
            |   |   |   |
            +---+---+---+
            ",
            "",
        ),
        knock(
            cell(1, 2),
            cell(1, 1),
            "
            +---+---+---+
            |       |   |
            +---+---+   +
            |   |   |   |
            +---+   +---+
            |   |   |   |
            +---+---+---+
            ",
            ", where b is above a",
        ),
        knock(
            cell(2, 2),
            cell(1, 2),
            "
            +---+---+---+
            |       |   |
            +---+---+   +
            |   |   |   |
            +---+---+---+
            |   |       |
            +---+---+---+
            ",
            ", where b is left of a",
        ),
        knock(cell(0, 1), cell(1, 2), HALF_CARVED, ", where they are diagonal"),
    ]
}

fn carve_maze_checks(rules: Rules) -> Vec<Check> {
    vec![
        Check::new(
            "carve_maze(3, &mut || 0.0), which always picks the first neighbor in the list",
            move || (rules.carve_maze)(3, &mut limited(|| 0.0, 3)),
            tidy(
                "
                +---+---+---+
                |           |
                +---+---+   +
                |       |   |
                +   +   +   +
                |   |       |
                +---+---+---+
                ",
            ),
            describe_maze,
        ),
        Check::new(
            "carve_maze(3, &mut || 0.99), which always picks the last neighbor",
            move || (rules.carve_maze)(3, &mut limited(|| 0.99, 3)),
            tidy(
                "
                +---+---+---+
                |   |       |
                +   +   +---+
                |   |       |
                +   +---+   +
                |           |
                +---+---+---+
                ",
            ),
            describe_maze,
        ),
        Check::new(
            "carve_maze(4, &mut random), where random() gives 0.5, 0.1, 0.9, 0.3, 0.7 in turn",
            move || (rules.carve_maze)(4, &mut limited(numbers(&[0.5, 0.1, 0.9, 0.3, 0.7]), 4)),
            tidy(
                "
                +---+---+---+---+
                |   |           |
                +   +---+   +   +
                |       |   |   |
                +---+   +---+   +
                |   |       |   |
                +   +---+   +   +
                |               |
                +---+---+---+---+
                ",
            ),
            describe_maze,
        ),
        Check::new(
            "carve_maze(8, &mut random), where random() gives 0.12, 0.81, 0.47, 0.33, 0.95, 0.6 in turn",
            move || (rules.carve_maze)(8, &mut limited(numbers(&[0.12, 0.81, 0.47, 0.33, 0.95, 0.6]), 8)),
            "63 openings between squares\n64 of 64 squares reached from the start",
            describe_shape,
        ),
    ]
}

fn shortest_way_checks(rules: Rules) -> Vec<Check> {
    let find = |drawing: &'static str, start: Cell, end: Cell, expected: Vec<Cell>, place: &str| {
        let marks = if start == end { vec![(start, "A")] } else { vec![(start, "A"), (end, "B")] };
        let notes = if start == end { "A is start and end" } else { "A is start, B is end" };
        let run = move || {
            let maze = maze_from(drawing);
            // A search that goes back and forth forever stops with a message.
            watched(maze.len(), || (rules.shortest_way)(&maze, start, end))
        };
        let check = Check::new(format!("shortest_way(&maze, {start:?}, {end:?}){place}"), run, describe_way_on(drawing)(&expected), describe_way_on(drawing));
        with_maze(check, drawing, marks, notes)
    };
    let winding = [(0, 0), (1, 0), (2, 0), (3, 0), (3, 1), (2, 1), (1, 1), (0, 1), (0, 2), (1, 2), (2, 2), (3, 2), (3, 3)];
    vec![
        find(WINDING, cell(0, 0), cell(3, 3), winding.iter().map(|&(col, row)| cell(col, row)).collect(), ""),
        find(RING, cell(1, 0), cell(2, 2), vec![cell(1, 0), cell(2, 0), cell(2, 1), cell(2, 2)], ", where there are two ways round"),
        find(RING, cell(1, 0), cell(0, 2), vec![cell(1, 0), cell(0, 0), cell(0, 1), cell(0, 2)], ", where there are two ways round"),
        find(RING, cell(2, 1), cell(2, 1), vec![cell(2, 1)], ", the same square"),
        find(RING, cell(1, 1), cell(2, 2), Vec::new(), ", where walls shut A in"),
    ]
}

/// The steps in the order to take them. Each needs only the ones before it.
pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "neighbor",
            file: "step01_neighbor.rs",
            goal: "Find the square next to a square, in one of four directions.",
            hint: "match direction { Direction::Up => ..., Direction::Right => ..., ... } with a new Cell in each arm: Cell { col: cell.col, row: cell.row - 1 } is the square above.",
            try_it: "Press an arrow key or W A S D: you move! Right through the walls, though, and even off the maze. Press New maze to get back in.",
            checks: neighbor_checks,
        },
        Step {
            name: "direction_to",
            file: "step02_direction_to.rs",
            goal: "Find which way a square right next to another one is.",
            hint: "Loop with for direction in DIRECTIONS, and return Some(direction) when neighbor(start, direction) == end. After the loop, return None.",
            try_it: "Click a square right next to you: you step there. The square under the mouse lights up when you can step to it.",
            checks: direction_to_checks,
        },
        Step {
            name: "is_inside",
            file: "step03_is_inside.rs",
            goal: "Find out whether a square is in the maze.",
            hint: "First let size = size as i32. Then cell.col >= 0 && cell.col < size, and the same for the row: four comparisons joined with &&, which means all of them have to be true.",
            try_it: "Walk to the edge of the maze: you stop there now, and the marker bumps into it. You still walk through the walls inside, though.",
            checks: is_inside_checks,
        },
        Step {
            name: "can_step",
            file: "step04_can_step.rs",
            goal: "Find out whether a wall is in the way.",
            hint: "maze[cell.row as usize][cell.col as usize] is the square's Walls, and walls[direction] is true where there's a wall. ! turns true into false and false into true.",
            try_it: "Walls stop you now. Follow the winding corridor down to the flag. It’s quickest if you hold the arrow keys.",
            checks: can_step_checks,
        },
        Step {
            name: "is_at_exit",
            file: "step05_is_at_exit.rs",
            goal: "Find out whether a square is the exit, in the bottom-right corner.",
            hint: "The last column is size - 1, and so is the last row. Turn size into an i32 to compare it with cell.col and cell.row, and join the two comparisons with &&.",
            try_it: "Reach the flag: you made it! The clock stops, and Best keeps your fastest time for each size.",
            checks: is_at_exit_checks,
        },
        Step {
            name: "unvisited_neighbors",
            file: "step06_unvisited_neighbors.rs",
            goal: "List the squares next to a square that are in the maze and not visited yet.",
            hint: "Make an empty Vec, then for direction in DIRECTIONS: let square = neighbor(cell, direction), and push it if is_inside(square, size) && !visited[square.row as usize][square.col as usize]. With &&, the right side is only looked at when the left one is true.",
            try_it: "Walk around: little arrows next to you point into the squares you haven’t been to yet. Handy at a fork!",
            checks: unvisited_neighbors_checks,
        },
        Step {
            name: "remove_wall",
            file: "step07_remove_wall.rs",
            goal: "Knock down the wall between two squares, on both sides.",
            hint: "let Some(direction) = direction_to(a, b) else { return maze }; Then maze[a.row as usize][a.col as usize][direction] = false, the same for b with direction.opposite(), and return maze.",
            try_it: "Press New maze and watch the digger: the walls come down behind it now, one by one. It still digs the same maze every time.",
            checks: remove_wall_checks,
        },
        Step {
            name: "carve_maze",
            file: "step08_carve_maze.rs",
            goal: "Carve a new random maze, depth-first, with a stack.",
            hint: "Inside the loop: let Some(&cell) = stack.last() else { break }; and let neighbors = unvisited_neighbors(cell, &visited, size). If neighbors.is_empty(), stack.pop(). Otherwise pick chosen, then maze = remove_wall(maze, cell, chosen), mark chosen as visited and stack.push(chosen).",
            try_it: "Every round has a new maze now! Watch the digger go deep, back up at dead ends, and dig on. Try the bigger sizes too.",
            checks: carve_maze_checks,
        },
        Step {
            name: "shortest_way",
            file: "step09_shortest_way.rs",
            goal: "Find the shortest way between two squares, breadth-first, with a queue.",
            hint: "Inside the loop: let way = queue[i].clone() and let cell = way[way.len() - 1]. For each direction, let square = neighbor(cell, direction); go there if can_step(maze, cell, direction) && !seen[square.row as usize][square.col as usize]: mark it as seen, and push a copy of way with square on the end.",
            try_it: "Press Show way: dots lead from you to the flag, and follow you as you walk. A round with Show way doesn’t count for Best, though.",
            checks: shortest_way_checks,
        },
    ]
}
