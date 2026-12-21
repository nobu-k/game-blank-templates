//! Puts the step functions together into a game that can be played.
//! Every function here that needs a step function takes the rules: the table of step functions.

use std::collections::BTreeMap;

use crate::Rules;
use crate::model::{GameState, SHUFFLE_MOVES, Tiles};

/// The solved puzzle: 1, 2, 3 and so on, with the gap last.
pub fn solved_tiles(size: usize) -> Tiles {
    let count = size * size;
    (0..count).map(|index| ((index + 1) % count) as u8).collect()
}

pub fn create_tiles(rules: &Rules, size: usize, random: &mut dyn FnMut() -> f64) -> Tiles {
    let moves = SHUFFLE_MOVES.iter().find(|(each, _)| *each == size).map_or(600, |(_, moves)| *moves);
    let solved = solved_tiles(size);
    let mut tiles = (rules.shuffle)(solved.clone(), moves, size, random);
    // Random slides can end up back at the start. Try again, but only a few
    // times, so that an unfinished shuffle in learning mode can't hang the game.
    let mut tries = 1;
    while tries < 5 && (rules.is_solved)(&tiles) {
        tiles = (rules.shuffle)(solved.clone(), moves, size, random);
        tries += 1;
    }
    tiles
}

/// How many tiles slid from before to after: every changed place but the gap's.
pub fn count_moves(before: &[u8], after: &[u8]) -> u32 {
    let changed = before.iter().enumerate().filter(|(index, tile)| after.get(*index) != Some(tile)).count();
    changed.saturating_sub(1) as u32
}

pub fn start_game(rules: &Rules, size: usize, tiles: Tiles, best: BTreeMap<usize, u32>) -> GameState {
    GameState {
        size,
        start: tiles.clone(),
        started_solved: (rules.is_solved)(&tiles),
        tiles,
        previous: None,
        moves: 0,
        started_at: None,
        solved_at: None,
        best,
        is_record: false,
    }
}

/// A click on the tile at index, or an arrow key that picked it, at the time now.
pub fn slide(rules: &Rules, state: &GameState, index: usize, now: f64) -> GameState {
    if state.solved_at.is_some() {
        return state.clone();
    }
    let tiles = (rules.slide_line)(state.tiles.clone(), index, state.size);
    let moved = count_moves(&state.tiles, &tiles);
    if moved == 0 {
        return state.clone();
    }
    let moves = state.moves + moved;
    let solved = (rules.is_solved)(&tiles);
    let mut next = GameState {
        previous: Some(state.tiles.clone()),
        tiles,
        moves,
        started_at: state.started_at.or(Some(now)),
        ..state.clone()
    };
    if solved {
        let best = state.best.get(&state.size).copied();
        next.solved_at = Some(now);
        next.is_record = !state.started_solved && best.is_none_or(|best| moves < best);
        if next.is_record {
            next.best.insert(state.size, moves);
        }
    }
    next
}

pub fn restart(rules: &Rules, state: &GameState) -> GameState {
    start_game(rules, state.size, state.start.clone(), state.best.clone())
}

pub fn new_game(rules: &Rules, state: &GameState, size: usize, tiles: Tiles) -> GameState {
    start_game(rules, size, tiles, state.best.clone())
}
