//! The steps of Snake, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{describe_snake, draw};
use crate::model::{COLS, Cell, Direction, ROWS};

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

/// A check about a snake shows the snake as a list, and on the board.
fn about(check: Check, snake: &[Cell], food: Option<Cell>) -> Check {
    let check = check.with_context("snake", describe_snake(snake));
    match food {
        Some(food) => check
            .with_context("food", format!("{food:?}"))
            .with_context("on the board (H is the head, o the body, * the food)", draw(snake, Some(food))),
        None => check.with_context("on the board (H is the head, o the body)", draw(snake, None)),
    }
}

fn straight() -> Vec<Cell> {
    vec![cell(5, 7), cell(4, 7), cell(3, 7)]
}

/// Going up, about to turn.
fn bent() -> Vec<Cell> {
    vec![cell(2, 1), cell(2, 2), cell(1, 2), cell(0, 2)]
}

/// Every cell of the board, row by row, every other row backwards.
fn full_board() -> Vec<Cell> {
    let mut cells: Vec<Cell> =
        (0..ROWS).flat_map(|row| (0..COLS).map(move |i| cell(if row % 2 == 1 { COLS - 1 - i } else { i }, row))).collect();
    cells.reverse();
    cells
}

fn next_cell(rules: Rules) -> Vec<Check> {
    [
        (cell(5, 7), Direction::Right, cell(6, 7)),
        (cell(5, 7), Direction::Up, cell(5, 6)),
        (cell(5, 7), Direction::Down, cell(5, 8)),
        (cell(0, 3), Direction::Left, cell(-1, 3)),
    ]
    .into_iter()
    .map(|(start, direction, expected)| {
        check(format!("next_cell({start:?}, Direction::{direction:?})"), move || (rules.next_cell)(start, direction), format!("{expected:?}"))
    })
    .collect()
}

fn move_snake(rules: Rules) -> Vec<Check> {
    let mv = move |snake: Vec<Cell>, direction: Direction, expected: Vec<Cell>, where_: &str| {
        let shown = snake.clone();
        about(
            Check::new(
                format!("move_snake(&snake, Direction::{direction:?}){where_}"),
                move || (rules.move_snake)(&snake, direction),
                describe_snake(&expected),
                |snake: &Vec<Cell>| describe_snake(snake),
            ),
            &shown,
            None,
        )
    };
    vec![
        mv(straight(), Direction::Right, vec![cell(6, 7), cell(5, 7), cell(4, 7)], ""),
        mv(straight(), Direction::Up, vec![cell(5, 6), cell(5, 7), cell(4, 7)], ""),
        mv(bent(), Direction::Right, vec![cell(3, 1), cell(2, 1), cell(2, 2), cell(1, 2)], ", where the snake has a bend"),
        mv(vec![cell(0, 0)], Direction::Down, vec![cell(0, 1)], ", where the snake is one cell long"),
    ]
}

fn turn(rules: Rules) -> Vec<Check> {
    use Direction::{Down, Left, Right, Up};
    [(Right, Up, Up), (Right, Down, Down), (Right, Left, Right), (Up, Down, Up), (Left, Left, Left)]
        .into_iter()
        .map(|(current, requested, expected)| {
            check(
                format!("turn(Direction::{current:?}, Direction::{requested:?})"),
                move || (rules.turn)(current, requested),
                format!("{expected:?}"),
            )
        })
        .collect()
}

fn hits_wall(rules: Rules) -> Vec<Check> {
    let corners = [cell(0, 0), cell(COLS - 1, 0), cell(0, ROWS - 1), cell(COLS - 1, ROWS - 1)];
    let names: Vec<String> = corners.iter().map(|corner| format!("{corner:?}")).collect();
    let hits = move |at: Cell, where_: &str| check(format!("hits_wall({at:?}), {where_}"), move || (rules.hits_wall)(at), "true");
    vec![
        check(
            format!("hits_wall for each corner of the board: {}", names.join(", ")),
            move || corners.map(|corner| (rules.hits_wall)(corner)),
            "[false, false, false, false]",
        ),
        hits(cell(COLS, 7), "right of the board"),
        hits(cell(7, ROWS), "below the board"),
        hits(cell(-1, 7), "left of the board"),
        hits(cell(7, -1), "above the board"),
    ]
}

fn same_cell(rules: Rules) -> Vec<Check> {
    [(cell(3, 4), cell(3, 4), "true"), (cell(3, 4), cell(4, 3), "false"), (cell(3, 4), cell(3, 5), "false"), (cell(3, 4), cell(2, 4), "false")]
        .into_iter()
        .map(|(a, b, expected)| check(format!("same_cell({a:?}, {b:?})"), move || (rules.same_cell)(a, b), expected))
        .collect()
}

fn random_free_cell(rules: Rules) -> Vec<Check> {
    let pick = move |snake: Vec<Cell>, random: f64, expected: Cell, where_: &str| {
        let shown = snake.clone();
        about(
            check(
                format!("random_free_cell(&snake, {random:?}), where the snake is {where_}"),
                move || (rules.random_free_cell)(&snake, random),
                format!("{:?}", Some(expected)),
            ),
            &shown,
            None,
        )
    };
    let top_left = vec![cell(0, 0), cell(1, 0), cell(2, 0)];
    let bottom_right = vec![cell(COLS - 1, ROWS - 1), cell(COLS - 2, ROWS - 1)];
    vec![
        pick(top_left.clone(), 0.0, cell(3, 0), "in the top left corner"),
        pick(top_left, 0.5, cell(11, 7), "in the top left corner"),
        pick(bottom_right, 0.999, cell(COLS - 3, ROWS - 1), "in the bottom right corner"),
        check("random_free_cell(&snake, 0.5), where the snake fills the board", move || (rules.random_free_cell)(&full_board(), 0.5), "None"),
    ]
}

fn move_or_grow(rules: Rules) -> Vec<Check> {
    let mv = move |direction: Direction, food: Cell, expected: Vec<Cell>| {
        about(
            Check::new(
                format!("move_or_grow(&snake, Direction::{direction:?}, {food:?})"),
                move || (rules.move_or_grow)(&straight(), direction, food),
                describe_snake(&expected),
                |snake: &Vec<Cell>| describe_snake(snake),
            ),
            &straight(),
            Some(food),
        )
    };
    let grown = |head: Cell| [vec![head], straight()].concat();
    vec![
        mv(Direction::Right, cell(6, 7), grown(cell(6, 7))),
        mv(Direction::Up, cell(6, 7), vec![cell(5, 6), cell(5, 7), cell(4, 7)]),
        mv(Direction::Up, cell(5, 6), grown(cell(5, 6))),
    ]
}

fn hits_itself(rules: Rules) -> Vec<Check> {
    let bites = move |snake: Vec<Cell>, expected: bool, where_: &str| {
        let shown = snake.clone();
        check(format!("hits_itself(&snake), where {where_}"), move || (rules.hits_itself)(&snake), format!("{expected:?}"))
            .with_context("snake", describe_snake(&shown))
            .with_context("on the board (H is the head, o the body, X the head on its body)", draw(&shown, None))
    };
    vec![
        bites(straight(), false, "the snake is straight"),
        bites(vec![cell(4, 6), cell(4, 5), cell(5, 5), cell(5, 6)], false, "the head is beside its tail"),
        bites(vec![cell(5, 6), cell(5, 5), cell(4, 5), cell(4, 6), cell(5, 6), cell(6, 6)], true, "the head is on its body"),
        bites(vec![cell(4, 6), cell(4, 5), cell(5, 5), cell(5, 6), cell(4, 6)], true, "the head is on its tail"),
        bites(vec![cell(2, 2)], false, "the snake is one cell long"),
    ]
}

fn speed_for(rules: Rules) -> Vec<Check> {
    [(3, "5.0"), (12, "8.0"), (24, "12.0"), (50, "12.0")]
        .into_iter()
        .map(|(length, speed)| check(format!("speed_for({length})"), move || (rules.speed_for)(length), speed))
        .collect()
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "next_cell",
            file: "step01_next_cell.rs",
            goal: "Find the cell next to a cell, in one of four directions.",
            hint: "A match has one arm for each direction: match direction { Direction::Up => ..., Direction::Down => ..., ... }. Each arm makes a new Cell: Cell { col: cell.col, row: cell.row - 1 } is the cell above.",
            try_it: "Press an arrow key: the snake sets off to the right! But it leaves a trail behind, and it runs off the board. Press New game to watch it again.",
            checks: next_cell,
        },
        Step {
            name: "move_snake",
            file: "step02_move_snake.rs",
            goal: "Move the snake one cell: a new head in front, and no tail.",
            hint: "&snake[..snake.len() - 1] is every cell but the last. Pass that to extend_from_slice instead of the whole snake.",
            try_it: "Press an arrow key: the snake slithers along, without a trail. It still leaves the board, though, and it won't turn yet.",
            checks: move_snake,
        },
        Step {
            name: "turn",
            file: "step03_turn.rs",
            goal: "Turn the way the player asks, but never back onto the snake itself.",
            hint: "A match can find the opposite of a direction: let opposite = match current { Direction::Up => Direction::Down, ... }; Then compare requested == opposite.",
            try_it: "Steer with the arrow keys or W A S D. Going right, press left: nothing happens. Nothing stops you at the walls yet.",
            checks: turn,
        },
        Step {
            name: "hits_wall",
            file: "step04_hits_wall.rs",
            goal: "Find out whether a cell is off the board.",
            hint: "|| means “or”. A cell is off the board if its col is less than 0, or its col is COLS or more, or the same for its row and ROWS.",
            try_it: "Steer into a wall: the game is over. Press Enter or New game to play again.",
            checks: hits_wall,
        },
        Step {
            name: "same_cell",
            file: "step05_same_cell.rs",
            goal: "Find out whether two cells are the same.",
            hint: "&& means “and”. Compare a.col with b.col, and a.row with b.row.",
            try_it: "Steer onto the apple: you score a point. The apple always comes back in the same place, though.",
            checks: same_cell,
        },
        Step {
            name: "random_free_cell",
            file: "step06_random_free_cell.rs",
            goal: "Pick a random cell that the snake isn't on.",
            hint: "Two for loops, one inside the other: for row in 0..ROWS { for col in 0..COLS { ... } }. snake.iter().any(|&part| same_cell(part, cell)) is true if any part of the snake is on cell. free.get(index) gives None for an empty Vec.",
            try_it: "Eat an apple: the next one pops up somewhere else, never under the snake.",
            checks: random_free_cell,
        },
        Step {
            name: "move_or_grow",
            file: "step07_move_or_grow.rs",
            goal: "Move the snake, but keep its tail when it reaches the food.",
            hint: "let head = next_cell(snake[0], direction); is where the head goes, and same_cell(head, food) tells you whether the food is there. vec![head] with the whole snake added by extend_from_slice is the snake with a new head and its tail still on.",
            try_it: "Eat a few apples: the snake grows longer with each one. It can still slide right through itself.",
            checks: move_or_grow,
        },
        Step {
            name: "hits_itself",
            file: "step08_hits_itself.rs",
            goal: "Find out whether the head is on another part of the snake.",
            hint: "&snake[1..] is every part but the head. Go through it with for part in &snake[1..], and compare each *part with snake[0] using same_cell. Or use .iter().any(...).",
            try_it: "Grow the snake to five or more, then run into your own body: the game is over.",
            checks: hits_itself,
        },
        Step {
            name: "speed_for",
            file: "step09_speed_for.rs",
            goal: "Make a longer snake go faster.",
            hint: "length as f64 turns the length into an f64, so you can divide it by 3.0 and add 4.0. a.min(b) gives the smaller of two numbers, so speed.min(12.0) is never more than 12.",
            try_it: "Eat apples: the snake gets faster as it grows. How long can you make it?",
            checks: speed_for,
        },
    ]
}
