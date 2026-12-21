//! Puts the step functions together into a game that can be played.
//! Every function here that needs a step function takes the rules: the
//! table of step functions.

use crate::Rules;
use crate::model::{
    CLEAR_SECONDS, COLS, Clear, GameState, LOCK_SECONDS, Piece, ROWS, ROWS_PER_LEVEL, Shape,
    Status, Well,
};

pub fn empty_well() -> Well {
    vec![vec![None; COLS as usize]; ROWS as usize]
}

/// The level, which starts at 1 and goes up every ten rows cleared.
pub fn level_for(lines: u32) -> u32 {
    1 + lines / ROWS_PER_LEVEL
}

/// A new piece of shape, at the top of the well in the middle.
pub fn spawn(shape: Shape) -> Piece {
    Piece {
        shape,
        blocks: shape.blocks(),
        col: (COLS - shape.box_size()) / 2,
        row: 0,
    }
}

/// A new game, waiting for its first key. The two random numbers pick the
/// first two shapes.
pub fn start_game(rules: &Rules, best: u32, random: [f64; 2]) -> GameState {
    let first = (rules.next_from_bag)(&[], random[0]);
    let second = (rules.next_from_bag)(&first.bag, random[1]);
    GameState {
        well: empty_well(),
        piece: Some(spawn(first.shape)),
        next: second.shape,
        bag: second.bag,
        clearing: Vec::new(),
        score: 0,
        lines: 0,
        best,
        status: Status::Ready,
        wait: 0.0,
        last_clear: None,
        is_record: false,
    }
}

/// Seconds a piece takes to fall one row at the current level.
pub fn fall_seconds(rules: &Rules, state: &GameState) -> f64 {
    let speed = (rules.speed_for)(level_for(state.lines));
    // A speed that isn't above 0 never lets the piece fall, as in the web version.
    if speed > 0.0 {
        1.0 / speed
    } else {
        f64::INFINITY
    }
}

/// Where the piece lands if it drops straight down.
pub fn landing(rules: &Rules, well: &Well, piece: Piece) -> Piece {
    (rules.move_piece)(piece, 0, (rules.drop_distance)(well, piece))
}

fn end_game(state: GameState) -> GameState {
    let is_record = state.score > state.best;
    let best = if is_record { state.score } else { state.best };
    GameState {
        status: Status::Over,
        is_record,
        best,
        ..state
    }
}

/// The next piece comes in at the top. If it doesn't fit, the game is over.
fn spawn_next(rules: &Rules, state: &GameState, well: Well, random: f64) -> GameState {
    let piece = spawn(state.next);
    let draw = (rules.next_from_bag)(&state.bag, random);
    let fits = (rules.fits)(&well, &(rules.cells_of)(piece));
    let spawned = GameState {
        well,
        piece: Some(piece),
        next: draw.shape,
        bag: draw.bag,
        clearing: Vec::new(),
        wait: 0.0,
        ..state.clone()
    };
    if fits { spawned } else { end_game(spawned) }
}

/// Puts the piece in the well. Rows it fills start to flash, and score.
fn lock(rules: &Rules, state: &GameState, piece: Piece, random: f64) -> GameState {
    let well = (rules.lock_piece)(state.well.clone(), piece);
    // Only rows the piece landed in can have just become full.
    let landed: Vec<i32> = (rules.cells_of)(piece)
        .iter()
        .map(|cell| cell.row)
        .collect();
    let rows: Vec<usize> = (rules.full_rows)(&well)
        .into_iter()
        .filter(|&row| landed.contains(&(row as i32)))
        .collect();
    if rows.is_empty() {
        return spawn_next(rules, state, well, random);
    }
    let level = level_for(state.lines);
    let lines = state.lines + rows.len() as u32;
    let points = (rules.score_for)(rows.len() as u32, level);
    let reached = level_for(lines);
    GameState {
        well,
        piece: None,
        last_clear: Some(Clear {
            lines: rows.len() as u32,
            points,
            level: (reached > level).then_some(reached),
        }),
        clearing: rows,
        wait: 0.0,
        score: state.score.saturating_add(points),
        lines,
        ..state.clone()
    }
}

/// The game seconds later. The piece falls at most one row per call, and
/// locks once it has lain on something for a moment. random picks the shape
/// that comes after the next one.
pub fn advance(rules: &Rules, state: &GameState, seconds: f64, random: f64) -> GameState {
    if state.status != Status::Playing {
        return state.clone();
    }
    let wait = state.wait + seconds;

    // Full rows flash for a moment, then go, and the next piece comes.
    let Some(piece) = state.piece else {
        if wait < CLEAR_SECONDS {
            return GameState {
                wait,
                ..state.clone()
            };
        }
        let well = (rules.clear_rows)(state.well.clone(), &state.clearing);
        return spawn_next(rules, state, well, random);
    };

    let interval = fall_seconds(rules, state);
    let below = (rules.move_piece)(piece, 0, 1);
    if (rules.fits)(&state.well, &(rules.cells_of)(below)) {
        if wait < interval {
            return GameState {
                wait,
                ..state.clone()
            };
        }
        // Never more than one row behind, however long a frame took.
        return GameState {
            piece: Some(below),
            wait: (wait - interval).min(interval),
            ..state.clone()
        };
    }
    if wait < interval.max(LOCK_SECONDS) {
        return GameState {
            wait,
            ..state.clone()
        };
    }
    lock(rules, state, piece, random)
}

/// Lets the player act on the piece. Starts a game that waits for its first
/// key; does nothing while paused, after the end, or while rows flash.
fn play(state: &GameState, act: impl FnOnce(&GameState, Piece) -> GameState) -> GameState {
    if matches!(state.status, Status::Paused | Status::Over) {
        return state.clone();
    }
    let started = GameState {
        status: Status::Playing,
        ..state.clone()
    };
    match started.piece {
        Some(piece) => act(&started, piece),
        None => started,
    }
}

/// One column to the left (-1) or to the right (1).
pub fn move_sideways(rules: &Rules, state: &GameState, dx: i32) -> GameState {
    play(state, |current, piece| {
        let moved = (rules.move_piece)(piece, dx, 0);
        if (rules.fits)(&current.well, &(rules.cells_of)(moved)) {
            GameState {
                piece: Some(moved),
                ..current.clone()
            }
        } else {
            current.clone()
        }
    })
}

pub fn turn(rules: &Rules, state: &GameState) -> GameState {
    play(state, |current, piece| {
        match (rules.wall_kick)(&current.well, (rules.rotate)(piece)) {
            Some(turned) => GameState {
                piece: Some(turned),
                ..current.clone()
            },
            None => current.clone(),
        }
    })
}

/// One row down, or locks a piece that lies on something.
pub fn soft_drop(rules: &Rules, state: &GameState, random: f64) -> GameState {
    play(state, |current, piece| {
        let below = (rules.move_piece)(piece, 0, 1);
        if (rules.fits)(&current.well, &(rules.cells_of)(below)) {
            GameState {
                piece: Some(below),
                wait: 0.0,
                ..current.clone()
            }
        } else {
            lock(rules, current, piece, random)
        }
    })
}

/// All the way down, and locks.
pub fn hard_drop(rules: &Rules, state: &GameState, random: f64) -> GameState {
    play(state, |current, piece| {
        lock(rules, current, landing(rules, &current.well, piece), random)
    })
}

/// Pauses a game in play, and starts or resumes one that stands still.
pub fn toggle_pause(state: &GameState) -> GameState {
    let status = match state.status {
        Status::Playing => Status::Paused,
        Status::Over => Status::Over,
        Status::Ready | Status::Paused => Status::Playing,
    };
    GameState {
        status,
        ..state.clone()
    }
}

/// Pauses a game in play, for when the window goes out of sight.
pub fn pause(state: &GameState) -> GameState {
    let status = if state.status == Status::Playing {
        Status::Paused
    } else {
        state.status
    };
    GameState {
        status,
        ..state.clone()
    }
}

pub fn new_game(rules: &Rules, state: &GameState, random: [f64; 2]) -> GameState {
    start_game(rules, state.best, random)
}
