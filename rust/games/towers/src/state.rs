//! Puts the functions in game.rs together into a game that can be played.
//! Every function here that needs a step function takes `&Rules` and calls
//! it through the table, so the game runs on a learner's functions too.

use std::collections::BTreeMap;

use crate::Rules;
use crate::model::{DROP_AT, Ending, Event, GameState, Move, Pegs, Watch, watch_seconds};

/// Three pegs, whatever a learner's function made of them, so the game can
/// draw them and the next function gets three.
pub fn three_pegs(mut pegs: Pegs) -> Pegs {
    pegs.resize(3, Vec::new());
    pegs
}

pub fn start_game(rules: &Rules, size: u32, best: BTreeMap<u32, u32>, round: u32) -> GameState {
    GameState {
        size,
        pegs: three_pegs((rules.start_pegs)(size)),
        lifted: None,
        moves: 0,
        best,
        is_record: false,
        last: None,
        watch: None,
        round,
    }
}

/// Whether a move goes from one of the three pegs to another.
pub fn is_move(step: Move) -> bool {
    step.from < 3 && step.to < 3
}

/// The top disc of a peg, as the learner's top_disc sees it.
pub fn top_of(rules: &Rules, pegs: &Pegs, peg: usize) -> u32 {
    pegs.get(peg).map_or(0, |discs| (rules.top_disc)(discs))
}

pub fn can_move(rules: &Rules, pegs: &Pegs, from: usize, to: usize) -> bool {
    (rules.can_move)(pegs, from, to)
}

pub fn is_solved(rules: &Rules, state: &GameState) -> bool {
    (rules.is_solved)(&state.pegs, state.size)
}

/// Whether the tower is across, and nothing more is going to move.
pub fn is_over(rules: &Rules, state: &GameState) -> bool {
    let is_playing = state.watch.as_ref().is_some_and(|watch| watch.ending.is_none());
    !is_playing && is_solved(rules, state)
}

fn with(state: &GameState, change: impl FnOnce(&mut GameState)) -> GameState {
    let mut next = state.clone();
    change(&mut next);
    next
}

pub fn try_move(rules: &Rules, state: &GameState, from: usize, to: usize, is_dragged: bool) -> GameState {
    let pegs = &state.pegs;
    if !can_move(rules, pegs, from, to) || pegs[from].is_empty() {
        // A clicked disc stays up, to try another peg. A dragged one falls back.
        return with(state, |next| {
            next.lifted = if is_dragged { None } else { Some(from) };
            next.last = Some(Event::Refused { from, to });
        });
    }
    let disc = top_of(rules, pegs, from);
    let after = three_pegs((rules.move_disc)(pegs.clone(), from, to));
    if after == *pegs {
        return with(state, |next| {
            next.lifted = None;
            next.last = Some(Event::PutBack { peg: from });
        });
    }
    let moves = state.moves + 1;
    let size = state.size;
    let is_record = state.watch.is_none()
        && (rules.is_solved)(&after, size)
        && state.best.get(&size).is_none_or(|best| moves < *best);
    with(state, |next| {
        next.pegs = after;
        next.lifted = None;
        next.moves = moves;
        if is_record {
            next.best.insert(size, moves);
        }
        next.is_record = is_record;
        next.last = Some(Event::Moved { from, to, disc, is_dragged });
    })
}

/// A fresh start, on which Watch plays plan: the solver's list of moves.
pub fn start_watch(rules: &Rules, state: &GameState, plan: Vec<Move>) -> GameState {
    let mut fresh = start_game(rules, state.size, state.best.clone(), state.round + 1);
    let ending = plan.is_empty().then_some(Ending::Unsolved);
    fresh.watch = Some(Watch { plan, done: 0, seconds: 0.0, is_paused: false, ending });
    fresh
}

/// Watch, seconds later. Each move takes watch_seconds: a rest, then the disc
/// goes up, and at DROP_AT of that time it comes down on its new peg.
pub fn advance_watch(rules: &Rules, state: &GameState, seconds: f32) -> GameState {
    let Some(watch) = &state.watch else { return state.clone() };
    if watch.is_paused || watch.ending.is_some() {
        return state.clone();
    }
    let period = watch_seconds(state.size);
    let mut after = state.clone();
    let mut time = watch.seconds + seconds;
    let mut done = watch.done;
    let mut ending = None;
    // A frame lasts at most 0.1 s, so only one or two things happen in one.
    for _ in 0..4 {
        if ending.is_some() {
            break;
        }
        let planned = watch.plan.get(done).copied();
        match (after.lifted, planned) {
            (None, _) => {
                if time < period {
                    break;
                }
                time -= period;
                match planned {
                    Some(step) if is_move(step) && can_move(rules, &after.pegs, step.from, step.to) => {
                        after.lifted = Some(step.from);
                        after.last = Some(Event::Lifted { peg: step.from });
                    }
                    _ => ending = Some(Ending::Refused),
                }
            }
            (Some(_), Some(step)) => {
                if time < period * DROP_AT {
                    break;
                }
                after = try_move(rules, &after, step.from, step.to, false);
                after.lifted = None;
                done += 1;
                if done >= watch.plan.len() {
                    ending = Some(if is_solved(rules, &after) { Ending::Solved } else { Ending::Unsolved });
                }
            }
            (Some(_), None) => ending = Some(Ending::Unsolved),
        }
    }
    after.watch = Some(Watch { plan: watch.plan.clone(), done, seconds: time, is_paused: false, ending });
    after
}

/// A click or key on a peg: lifts its top disc, or drops the lifted disc on
/// it. The peg of the lifted disc puts it back.
pub fn pick(rules: &Rules, state: &GameState, peg: usize) -> GameState {
    if let Some(watch) = &state.watch {
        if watch.ending.is_none() {
            return state.clone();
        }
        return with(state, |next| next.last = Some(Event::Busy));
    }
    if is_solved(rules, state) {
        return state.clone();
    }
    match state.lifted {
        None if top_of(rules, &state.pegs, peg) == 0 => with(state, |next| next.last = Some(Event::Empty { peg })),
        None => with(state, |next| {
            next.lifted = Some(peg);
            next.last = Some(Event::Lifted { peg });
        }),
        Some(lifted) if lifted == peg => with(state, |next| {
            next.lifted = None;
            next.last = Some(Event::PutBack { peg });
        }),
        Some(lifted) => try_move(rules, state, lifted, peg, false),
    }
}

/// A disc dragged off peg from and let go over peg to.
pub fn drop(rules: &Rules, state: &GameState, from: usize, to: usize) -> GameState {
    if state.watch.is_some() || is_solved(rules, state) {
        return state.clone();
    }
    if from == to {
        return with(state, |next| {
            next.lifted = None;
            next.last = Some(Event::PutBack { peg: from });
        });
    }
    try_move(rules, state, from, to, true)
}

/// Puts the lifted disc back.
pub fn let_go(state: &GameState) -> GameState {
    match state.lifted {
        Some(peg) if state.watch.is_none() => with(state, |next| {
            next.lifted = None;
            next.last = Some(Event::PutBack { peg });
        }),
        _ => state.clone(),
    }
}

pub fn restart(rules: &Rules, state: &GameState) -> GameState {
    start_game(rules, state.size, state.best.clone(), state.round + 1)
}

pub fn new_game(rules: &Rules, state: &GameState, size: u32) -> GameState {
    start_game(rules, size, state.best.clone(), state.round + 1)
}

/// Starts again from the beginning, and lets the solver play.
pub fn watch(rules: &Rules, state: &GameState) -> GameState {
    start_watch(rules, state, (rules.solve)(state.size, 0, 2))
}

/// Pauses Watch or lets it go on; with pause_only, only pauses it.
pub fn toggle_pause(state: &GameState, pause_only: bool) -> GameState {
    let Some(watch) = &state.watch else { return state.clone() };
    if watch.ending.is_some() {
        return state.clone();
    }
    let is_paused = pause_only || !watch.is_paused;
    if is_paused == watch.is_paused {
        return state.clone();
    }
    with(state, |next| {
        if let Some(watch) = &mut next.watch {
            watch.is_paused = is_paused;
        }
    })
}
