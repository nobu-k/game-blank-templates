//! Puts the step functions together into a game that can be played.
//! Every function here that needs a step function takes the rules: the
//! table of step functions.

use crate::Rules;
use crate::model::{Direction, Ending, GameState, MAX_TURNS, START_DIRECTION, START_SNAKE, Status};

/// A new game, waiting for its first key. random picks where the food goes.
pub fn start_game(rules: &Rules, best: u32, random: f64, round: u32) -> GameState {
    GameState {
        snake: START_SNAKE.to_vec(),
        direction: START_DIRECTION,
        turns: Vec::new(),
        food: (rules.random_free_cell)(&START_SNAKE, random),
        score: 0,
        best,
        status: Status::Ready,
        wait: 0.0,
        ending: None,
        is_record: false,
        round,
    }
}

/// Seconds between two moves of the snake.
pub fn move_seconds(rules: &Rules, state: &GameState) -> f64 {
    let speed = (rules.speed_for)(state.snake.len());
    // A speed that isn't above 0 never moves the snake, as in the web version.
    if speed > 0.0 { 1.0 / speed } else { f64::INFINITY }
}

/// The way the snake faces: where it goes next, as far as anyone knows.
pub fn facing(state: &GameState) -> Direction {
    state.turns.last().copied().unwrap_or(state.direction)
}

/// Lines up a turn for a coming move, so quick presses all count, one move
/// each. Also starts a game that waits for its first key, or resumes one.
pub fn steer(rules: &Rules, state: &GameState, requested: Direction) -> GameState {
    if state.status == Status::Over {
        return state.clone();
    }
    let last = facing(state);
    let next = (rules.turn)(last, requested);
    let mut turns = state.turns.clone();
    if next != last && turns.len() < MAX_TURNS {
        turns.push(next);
    }
    GameState { turns, status: Status::Playing, ..state.clone() }
}

fn end_game(state: GameState, ending: Ending) -> GameState {
    let is_record = state.score > state.best;
    let best = if is_record { state.score } else { state.best };
    GameState { status: Status::Over, ending: Some(ending), is_record, best, ..state }
}

/// The game seconds later. The snake moves at most once per call. random
/// picks where new food goes.
pub fn advance(rules: &Rules, state: &GameState, seconds: f64, random: f64) -> GameState {
    let Some(food) = state.food else { return state.clone() };
    if state.status != Status::Playing {
        return state.clone();
    }
    let wait = state.wait + seconds;
    let interval = move_seconds(rules, state);
    if wait < interval {
        return GameState { wait, ..state.clone() };
    }

    let direction = state.turns.first().copied().unwrap_or(state.direction);
    let turns = state.turns.iter().skip(1).copied().collect();
    let snake = (rules.move_or_grow)(&state.snake, direction, food);
    let Some(&head) = snake.first() else { panic!("move_or_grow gave back an empty snake") };
    // The snake stays where it was, looking at what it ran into.
    if (rules.hits_wall)(head) {
        return end_game(GameState { direction, turns: Vec::new(), ..state.clone() }, Ending::Wall);
    }
    if (rules.hits_itself)(&snake) {
        return end_game(GameState { direction, turns: Vec::new(), ..state.clone() }, Ending::Itself);
    }

    let ate = (rules.same_cell)(head, food);
    let food = if ate { (rules.random_free_cell)(&snake, random) } else { Some(food) };
    let moved = GameState {
        snake,
        direction,
        turns,
        food,
        score: if ate { state.score + 1 } else { state.score },
        wait: wait - interval,
        ..state.clone()
    };
    if food.is_some() { moved } else { end_game(moved, Ending::Full) }
}

/// Pauses a moving snake, and starts or resumes one that stands still.
pub fn toggle_pause(state: &GameState) -> GameState {
    let status = match state.status {
        Status::Playing => Status::Paused,
        Status::Over => Status::Over,
        Status::Ready | Status::Paused => Status::Playing,
    };
    GameState { status, ..state.clone() }
}

/// Pauses a moving snake, for when the window goes out of sight.
pub fn pause(state: &GameState) -> GameState {
    let status = if state.status == Status::Playing { Status::Paused } else { state.status };
    GameState { status, ..state.clone() }
}

pub fn new_game(rules: &Rules, state: &GameState, random: f64) -> GameState {
    start_game(rules, state.best, random, state.round + 1)
}
