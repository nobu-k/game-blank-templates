//! Puts the functions in game.rs together into a game that can be played.
//! Every function here that needs a step takes the rules and calls it through
//! them, so the game runs on a learner's functions too.

use crate::Rules;
use crate::mazes::{carve_walk, closed_maze, is_on_maze};
use crate::model::{
    BestTimes, Bump, BumpKind, Carving, Cell, DIRECTIONS, Direction, GameState, HOLD_SECONDS, Maze, REPEAT_SECONDS, START, Size, Status, Visited,
};

/// random for a carving. A carving needs about one number for each square, so
/// a learner's carving that keeps asking stops with a panic, rather than
/// freezing the window.
pub fn for_carving(random: &mut dyn FnMut() -> f64, squares: usize) -> impl FnMut() -> f64 + '_ {
    let limit = 4 * squares * squares;
    let mut calls = 0;
    move || {
        calls += 1;
        if calls > limit {
            panic!(
                "carve_maze called random() more than {limit} times for {} squares. Does it mark every square it carves to as visited?",
                squares * squares
            );
        }
        random()
    }
}

pub fn nothing_visited(size: usize) -> Visited {
    vec![vec![false; size]; size]
}

/// visited with cell visited too.
pub fn visit(visited: &Visited, cell: Cell) -> Visited {
    let mut visited = visited.clone();
    if is_on_maze(&visited, cell) {
        visited[cell.row as usize][cell.col as usize] = true;
    }
    visited
}

fn is_square(maze: &Maze, squares: usize) -> bool {
    maze.len() == squares && maze.iter().all(|row| row.len() == squares)
}

fn start_carving(size: Size, maze: &Maze, random: &mut dyn FnMut() -> f64) -> Option<Carving> {
    let squares = size.squares();
    // A maze of the wrong shape shows at once, without its carving.
    if !is_square(maze, squares) {
        return None;
    }
    let walk = carve_walk(maze, random);
    if walk.len() < 2 {
        return None;
    }
    Some(Carving {
        speed: (walk.len() - 1) as f64 / size.carve_seconds(),
        walk,
        shown: 0.0,
        maze: closed_maze(squares),
        carved: visit(&nothing_visited(squares), START),
        stack: vec![START],
    })
}

pub fn start_round(rules: &Rules, size: Size, best: BestTimes, animate: bool, round: u32, random: &mut dyn FnMut() -> f64) -> GameState {
    let squares = size.squares();
    let maze = (rules.carve_maze)(squares, &mut for_carving(random, squares));
    let carving = if animate { start_carving(size, &maze, random) } else { None };
    GameState {
        size,
        maze,
        player: START,
        trail: visit(&nothing_visited(squares), START),
        steps: 0,
        seconds: 0.0,
        status: if carving.is_some() { Status::Carving } else { Status::Ready },
        carving,
        held: Vec::new(),
        hold_wait: 0.0,
        show_way: false,
        helped: false,
        best,
        is_record: false,
        bump: None,
        round,
    }
}

pub fn finish_carving(state: &GameState) -> GameState {
    let mut state = state.clone();
    if state.status == Status::Carving {
        state.status = Status::Ready;
        state.carving = None;
    }
    state
}

/// The carving seconds further on: the digger moves, and knocks down walls.
pub fn carve(rules: &Rules, state: &GameState, seconds: f64) -> GameState {
    let Some(carving) = &state.carving else { return finish_carving(state) };
    let last = (carving.walk.len() - 1) as f64;
    let shown = (carving.shown + seconds.max(0.0) * carving.speed).min(last);
    let mut maze = carving.maze.clone();
    let mut carved = carving.carved.clone();
    let mut stack = carving.stack.clone();
    for index in (carving.shown.floor() as usize + 1)..=(shown.floor() as usize) {
        let cell = carving.walk[index];
        if is_on_maze(&carved, cell) && carved[cell.row as usize][cell.col as usize] {
            // Back one square, to where there is more to dig.
            stack.pop();
        } else if let Some(&from) = stack.last() {
            maze = (rules.remove_wall)(maze, from, cell);
            carved = visit(&carved, cell);
            stack.push(cell);
        }
    }
    if shown >= last {
        return finish_carving(state);
    }
    let mut state = state.clone();
    state.carving = Some(Carving { shown, maze, carved, stack, ..carving.clone() });
    state
}

fn bumped(state: &GameState, kind: BumpKind, direction: Option<Direction>) -> GameState {
    let count = state.bump.map_or(0, |bump| bump.count) + 1;
    GameState { bump: Some(Bump { kind, direction, count }), ..state.clone() }
}

fn win(mut state: GameState) -> GameState {
    let squares = state.size.squares() as i32;
    let seconds = (state.seconds * 10.0 + 0.5).floor() / 10.0;
    let best = state.best[state.size.index()];
    // Only the real exit counts, whatever a step in learning mode says.
    let is_real_exit = state.player == Cell { col: squares - 1, row: squares - 1 };
    let is_record = is_real_exit && !state.helped && best.is_none_or(|best| seconds < best);
    state.status = Status::Won;
    state.seconds = seconds;
    state.held.clear();
    state.show_way = false;
    state.is_record = is_record;
    if is_record {
        state.best[state.size.index()] = Some(seconds);
    }
    state
}

pub fn is_walking(state: &GameState) -> bool {
    matches!(state.status, Status::Ready | Status::Playing)
}

/// One step in direction, unless a wall or the edge is in the way.
pub fn walk(rules: &Rules, state: &GameState, direction: Direction) -> GameState {
    if !is_walking(state) {
        return state.clone();
    }
    let squares = state.size.squares();
    let player = state.player;
    let following = (rules.neighbor)(player, direction);
    if following == player {
        return state.clone();
    }
    if !(rules.is_inside)(following, squares) {
        return bumped(state, BumpKind::Edge, Some(direction));
    }
    if is_on_maze(&state.maze, player) && !(rules.can_step)(&state.maze, player, direction) {
        return bumped(state, BumpKind::Wall, Some(direction));
    }
    let moved = GameState {
        player: following,
        trail: visit(&state.trail, following),
        steps: state.steps + 1,
        status: Status::Playing,
        bump: None,
        ..state.clone()
    };
    if (rules.is_at_exit)(following, squares) { win(moved) } else { moved }
}

/// The game seconds later: the carving goes on, the clock runs, and a held key walks.
pub fn advance(rules: &Rules, state: &GameState, passed: f64) -> GameState {
    let seconds = passed.max(0.0);
    let mut following = if state.status == Status::Carving { carve(rules, state, seconds) } else { state.clone() };
    if following.status == Status::Playing {
        following.seconds += seconds;
    }
    let Some(&direction) = following.held.last() else { return following };
    if !is_walking(&following) {
        return following;
    }
    let mut wait = following.hold_wait + seconds;
    // A slow frame can make up for a few steps, but no more.
    for _ in 0..3 {
        if wait < REPEAT_SECONDS {
            break;
        }
        wait -= REPEAT_SECONDS;
        following = walk(rules, &following, direction);
    }
    if following.status != Status::Won {
        following.hold_wait = wait.min(REPEAT_SECONDS);
    }
    following
}

/// An arrow key goes down: one step now, and more while it stays down.
pub fn press(rules: &Rules, state: &GameState, direction: Direction) -> GameState {
    // The first key during the carving only skips it.
    if state.status == Status::Carving {
        return finish_carving(state);
    }
    let mut moved = walk(rules, state, direction);
    if !is_walking(&moved) {
        return moved;
    }
    moved.held = state.held.iter().copied().filter(|&each| each != direction).chain([direction]).collect();
    // The next step comes HOLD_SECONDS later, and then every REPEAT_SECONDS.
    moved.hold_wait = REPEAT_SECONDS - HOLD_SECONDS;
    moved
}

pub fn release(state: &GameState, direction: Direction) -> GameState {
    let mut state = state.clone();
    state.held.retain(|&each| each != direction);
    state
}

/// Lets go of every key, for when the window loses the focus.
pub fn release_all(state: &GameState) -> GameState {
    GameState { held: Vec::new(), ..state.clone() }
}

/// One step, from a drag on the maze.
pub fn drag_step(rules: &Rules, state: &GameState, direction: Direction) -> GameState {
    if state.status == Status::Carving {
        return finish_carving(state);
    }
    walk(rules, state, direction)
}

/// A click on a square.
pub fn walk_to(rules: &Rules, state: &GameState, cell: Cell) -> GameState {
    if state.status == Status::Carving {
        return finish_carving(state);
    }
    if !is_walking(state) || cell == state.player {
        return state.clone();
    }
    match (rules.direction_to)(state.player, cell) {
        Some(direction) => walk(rules, state, direction),
        None => bumped(state, BumpKind::Far, None),
    }
}

/// Shows the new maze at once, without the rest of its carving.
pub fn skip(state: &GameState) -> GameState {
    finish_carving(state)
}

pub fn toggle_way(state: &GameState) -> GameState {
    if !is_walking(state) {
        return state.clone();
    }
    GameState { show_way: !state.show_way, helped: true, bump: None, ..state.clone() }
}

pub fn new_round(rules: &Rules, state: &GameState, size: Size, animate: bool, random: &mut dyn FnMut() -> f64) -> GameState {
    start_round(rules, size, state.best, animate, state.round + 1, random)
}

/// The sides of your square that lead to a square you haven't been to.
pub fn openings(rules: &Rules, state: &GameState) -> Vec<Direction> {
    if !is_walking(state) || !is_on_maze(&state.maze, state.player) {
        return Vec::new();
    }
    let mut found = Vec::new();
    for cell in (rules.unvisited_neighbors)(state.player, &state.trail, state.size.squares()) {
        if let Some(direction) = (rules.direction_to)(state.player, cell)
            && !found.contains(&direction)
            && (rules.can_step)(&state.maze, state.player, direction)
        {
            found.push(direction);
        }
    }
    found
}

pub fn is_dead_end(rules: &Rules, state: &GameState) -> bool {
    if !is_walking(state) || !is_on_maze(&state.maze, state.player) || state.player == START {
        return false;
    }
    DIRECTIONS.into_iter().filter(|&direction| (rules.can_step)(&state.maze, state.player, direction)).count() == 1
}
