//! The line under the board: what just happened, or what to do.

use kit::ui::count;

use crate::Rules;
use crate::model::{Ending, Event, GameState, PEG_NAMES};
use crate::state;

fn name(peg: usize) -> String {
    format!("the {} peg", PEG_NAMES.get(peg).unwrap_or(&"missing"))
}

/// Such as "the middle peg", or "the middle or the right peg".
fn name_pegs(pegs: &[usize]) -> String {
    let names: Vec<&str> = pegs.iter().map(|peg| PEG_NAMES[*peg]).collect();
    format!("the {} peg", names.join(" or the "))
}

/// What Watch is doing, or how it ended.
fn describe_watch(rules: &Rules, state: &GameState) -> String {
    let Some(watch) = &state.watch else { return String::new() };
    let total = watch.plan.len();
    let planned = watch.plan.get(watch.done).copied();
    match watch.ending {
        Some(Ending::Solved) => return format!("The solver moved the whole tower in {}.", count(state.moves as usize, "move")),
        Some(Ending::Unsolved) if total == 0 => return "The solver's plan has no moves in it.".to_owned(),
        Some(Ending::Unsolved) => {
            return format!("The solver's plan ran out after {}, before the whole tower was on the right peg.", count(total, "move"));
        }
        Some(Ending::Refused) => {
            return match planned {
                Some(step) if state::is_move(step) => format!(
                    "Move {} of the solver's plan, from {} to {}, isn't allowed, so Watch stops there.",
                    watch.done + 1,
                    name(step.from),
                    name(step.to)
                ),
                _ => format!("Move {} of the solver's plan isn't a move from one peg to another, so Watch stops there.", watch.done + 1),
            };
        }
        None => {}
    }
    if watch.is_paused {
        return format!("Paused after move {} of {total}. Press Resume, or P, to go on.", watch.done);
    }
    if let (Some(lifted), Some(step)) = (state.lifted, planned) {
        let disc = state::top_of(rules, &state.pegs, lifted);
        return format!("Move {} of {total}: disc {disc} from {} to {}.", watch.done + 1, name(step.from), name(step.to));
    }
    if let Some(Event::Moved { from, to, disc, .. }) = state.last {
        return format!("Move {} of {total}: disc {disc} from {} to {}.", watch.done, name(from), name(to));
    }
    format!("The solver's plan has {}. Watch!", count(total, "move"))
}

pub fn describe_state(rules: &Rules, state: &GameState) -> String {
    if state.last == Some(Event::Busy) {
        return "That was the solver's game. Press Restart to play your own.".to_owned();
    }
    if state.watch.is_some() {
        return describe_watch(rules, state);
    }
    if state::is_over(rules, state) {
        return format!("The whole tower is on the right peg, after {}.", count(state.moves as usize, "move"));
    }
    let pegs = &state.pegs;
    match state.last {
        Some(Event::Refused { from, to }) => {
            let disc = state::top_of(rules, pegs, from);
            let below = state::top_of(rules, pegs, to);
            if below > 0 {
                format!("Disc {disc} can't go on disc {below}: only on a larger disc, or on an empty peg.")
            } else {
                format!("Disc {disc} can't go on {}.", name(to))
            }
        }
        Some(Event::Lifted { peg }) if state.lifted.is_some() => {
            let disc = state::top_of(rules, pegs, peg);
            let targets: Vec<usize> = (0..3).filter(|to| *to != peg && state::can_move(rules, pegs, peg, *to)).collect();
            if targets.is_empty() {
                format!("Disc {disc} is up, but it can't go anywhere. Put it back on {}.", name(peg))
            } else {
                format!("Disc {disc} is up. It can go on {}.", name_pegs(&targets))
            }
        }
        Some(Event::Moved { from, to, disc, .. }) => format!("Disc {disc} went from {} to {}.", name(from), name(to)),
        Some(Event::PutBack { peg }) => format!("Disc {} is back down on {}.", state::top_of(rules, pegs, peg), name(peg)),
        Some(Event::Empty { peg }) => format!("The {} peg is empty: there's no disc to lift.", PEG_NAMES[peg]),
        _ => "Move the tower to the right peg, never a disc on a smaller one. Click a peg, or press 1, 2 or 3, to lift its top disc."
            .to_owned(),
    }
}
