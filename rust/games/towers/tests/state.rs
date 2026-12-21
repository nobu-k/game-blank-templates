//! The game put together from the finished functions, without a window.

use std::collections::BTreeMap;

use towers::describe::describe_state;
use towers::drawing::{describe_moves, draw_pegs, pegs_in_code};
use towers::model::{Ending, Event, GameState, Move, watch_seconds};
use towers::{SOLUTION, game, state};

const RULES: towers::Rules = SOLUTION;

fn start(size: u32) -> GameState {
    state::start_game(&RULES, size, BTreeMap::new(), 0)
}

fn with_best(size: u32, best: &[(u32, u32)]) -> GameState {
    state::start_game(&RULES, size, best.iter().copied().collect(), 0)
}

fn pick(state: &GameState, pegs: &[usize]) -> GameState {
    pegs.iter().fold(state.clone(), |state, peg| state::pick(&RULES, &state, *peg))
}

/// Clicks the two pegs of each move.
fn click_moves(state: &GameState, moves: &[Move]) -> GameState {
    moves.iter().fold(state.clone(), |state, step| pick(&state, &[step.from, step.to]))
}

/// Runs Watch in frames of 1/20 s until it ends, or for at most a minute.
fn watch_to_the_end(state: &GameState) -> GameState {
    let mut state = state.clone();
    for _ in 0..1200 {
        if state.watch.as_ref().is_none_or(|watch| watch.ending.is_some()) {
            break;
        }
        state = state::advance_watch(&RULES, &state, 0.05);
    }
    state
}

fn moves(list: &[(usize, usize)]) -> Vec<Move> {
    list.iter().map(|&(from, to)| Move { from, to }).collect()
}

fn pegs(state: &GameState) -> String {
    format!("{:?}", state.pegs)
}

#[test]
fn a_game_starts_with_every_disc_on_the_left_peg() {
    let state = start(4);
    assert_eq!(pegs(&state), "[[4, 3, 2, 1], [], []]");
    assert_eq!((state.moves, state.lifted, state.watch.is_none()), (0, None, true));
}

#[test]
fn picking_lifts_the_top_disc_and_puts_it_back() {
    let lifted = pick(&start(3), &[0]);
    assert_eq!(lifted.lifted, Some(0));
    let back = pick(&lifted, &[0]);
    assert_eq!(back.lifted, None);
    assert_eq!(back.last, Some(Event::PutBack { peg: 0 }));
    assert_eq!(back.pegs, start(3).pegs);
}

#[test]
fn picking_an_empty_peg_lifts_nothing() {
    let state = pick(&start(3), &[1]);
    assert_eq!(state.lifted, None);
    assert_eq!(state.last, Some(Event::Empty { peg: 1 }));
}

#[test]
fn the_lifted_disc_moves_to_another_peg_and_counts() {
    let state = pick(&start(3), &[0, 2]);
    assert_eq!(pegs(&state), "[[3, 2], [], [1]]");
    assert_eq!((state.moves, state.lifted), (1, None));
}

#[test]
fn a_clicked_disc_stays_up_when_it_may_not_go_there() {
    let state = pick(&start(3), &[0, 2, 0, 2]);
    assert_eq!(draw_pegs(&state.pegs), " 2   |   |\n 3   |   1\n--- --- ---");
    assert_eq!((state.moves, state.lifted), (1, Some(0)));
    assert_eq!(state.last, Some(Event::Refused { from: 0, to: 2 }));
}

#[test]
fn a_dragged_disc_falls_back_when_it_may_not_go_there() {
    let one = state::drop(&RULES, &start(3), 0, 1);
    assert_eq!(pegs(&one), "[[3, 2], [1], []]");
    let refused = state::drop(&RULES, &pick(&one, &[0]), 0, 1);
    assert_eq!(refused.pegs, one.pegs);
    assert_eq!(refused.lifted, None);
}

#[test]
fn let_go_puts_the_disc_back() {
    let state = state::let_go(&pick(&start(3), &[0]));
    assert_eq!(state.lifted, None);
    assert_eq!(state::let_go(&start(3)), start(3));
}

#[test]
fn the_game_ends_on_the_right_peg_and_keeps_the_fewest_moves() {
    let solved = click_moves(&start(3), &game::solve(3, 0, 2));
    assert!(state::is_over(&RULES, &solved));
    assert_eq!((solved.moves, solved.is_record), (7, true));
    assert_eq!(solved.best, BTreeMap::from([(3, 7)]));
    assert_eq!(pick(&solved, &[2]), solved);
}

#[test]
fn a_longer_game_keeps_the_best() {
    let mut detour = moves(&[(0, 1), (1, 0)]);
    detour.extend(game::solve(3, 0, 2));
    let solved = click_moves(&with_best(3, &[(3, 7), (5, 40)]), &detour);
    assert!(state::is_over(&RULES, &solved));
    assert_eq!((solved.moves, solved.is_record), (9, false));
    assert_eq!(solved.best, BTreeMap::from([(3, 7), (5, 40)]));
}

#[test]
fn restart_and_new_game_keep_the_best() {
    let solved = click_moves(&start(3), &game::solve(3, 0, 2));
    let restarted = state::restart(&RULES, &solved);
    assert_eq!((restarted.size, restarted.moves, restarted.round), (3, 0, solved.round + 1));
    assert_eq!(restarted.best, BTreeMap::from([(3, 7)]));
    let bigger = state::new_game(&RULES, &solved, 6);
    assert_eq!((bigger.size, bigger.pegs[0].len()), (6, 6));
    assert_eq!(bigger.best, BTreeMap::from([(3, 7)]));
}

#[test]
fn watch_plays_the_solvers_plan_without_touching_the_best() {
    let played = pick(&with_best(4, &[(4, 20)]), &[0]);
    let watching = state::watch(&RULES, &played);
    assert_eq!((watching.lifted, watching.moves), (None, 0));
    assert_eq!(watching.watch.as_ref().unwrap().plan.len(), 15);
    let done = watch_to_the_end(&watching);
    assert_eq!(done.watch.as_ref().unwrap().ending, Some(Ending::Solved));
    assert_eq!(done.moves, 15);
    assert!(game::is_solved(&done.pegs, 4) && state::is_over(&RULES, &done));
    assert_eq!(done.best, BTreeMap::from([(4, 20)]));
    assert!(!done.is_record);
}

#[test]
fn watch_moves_seven_discs_in_127_moves() {
    let done = watch_to_the_end(&state::watch(&RULES, &start(7)));
    assert_eq!(done.watch.as_ref().unwrap().ending, Some(Ending::Solved));
    assert_eq!(done.moves, 127);
    assert_eq!(pegs(&done), "[[], [], [7, 6, 5, 4, 3, 2, 1]]");
}

#[test]
fn watch_lifts_a_disc_and_brings_it_down_a_moment_later() {
    let watching = state::start_watch(&RULES, &start(3), moves(&[(0, 2)]));
    let period = watch_seconds(3);
    let resting = state::advance_watch(&RULES, &watching, period * 0.9);
    assert_eq!(resting.lifted, None);
    let up = state::advance_watch(&RULES, &resting, period * 0.2);
    assert_eq!((up.lifted, up.moves), (Some(0), 0));
    let down = state::advance_watch(&RULES, &up, period * 0.5);
    assert_eq!(down.lifted, None);
    assert_eq!(pegs(&down), "[[3, 2], [], [1]]");
    assert_eq!(down.watch.unwrap().ending, Some(Ending::Unsolved));
}

#[test]
fn watch_stops_at_a_move_that_isnt_allowed() {
    let done = watch_to_the_end(&state::start_watch(&RULES, &start(3), moves(&[(0, 1), (0, 1)])));
    let watch = done.watch.as_ref().unwrap();
    assert_eq!((watch.ending, watch.done), (Some(Ending::Refused), 1));
    assert_eq!(pegs(&done), "[[3, 2], [1], []]");
    assert!(describe_state(&RULES, &done).contains("from the left peg to the middle peg, isn't allowed"));
}

#[test]
fn watch_stops_at_something_that_isnt_a_move() {
    let done = watch_to_the_end(&state::start_watch(&RULES, &start(3), moves(&[(0, 2), (0, 5)])));
    let watch = done.watch.as_ref().unwrap();
    assert_eq!((watch.ending, watch.done), (Some(Ending::Refused), 1));
    assert!(describe_state(&RULES, &done).contains("isn't a move from one peg to another"));
}

#[test]
fn watch_ends_at_once_when_the_plan_is_empty() {
    let state = state::start_watch(&RULES, &start(3), Vec::new());
    assert_eq!(state.watch.as_ref().unwrap().ending, Some(Ending::Unsolved));
    assert_eq!(describe_state(&RULES, &state), "The solver's plan has no moves in it.");
}

#[test]
fn watch_pauses_and_takes_no_picks_while_it_plays() {
    let watching = state::watch(&RULES, &start(3));
    let paused = state::toggle_pause(&watching, false);
    assert!(paused.watch.as_ref().unwrap().is_paused);
    assert_eq!(state::advance_watch(&RULES, &paused, 5.0), paused);
    assert_eq!(state::toggle_pause(&paused, true), paused);
    assert!(!state::toggle_pause(&paused, false).watch.unwrap().is_paused);
    assert_eq!(pick(&watching, &[0]), watching);
}

#[test]
fn a_pick_after_watch_says_whose_game_it_was() {
    let done = watch_to_the_end(&state::watch(&RULES, &start(3)));
    let busy = pick(&done, &[1]);
    assert_eq!(busy.last, Some(Event::Busy));
    assert_eq!(describe_state(&RULES, &busy), "That was the solver's game. Press Restart to play your own.");
    let own = state::restart(&RULES, &done);
    assert!(own.watch.is_none());
    assert_eq!(pegs(&own), "[[3, 2, 1], [], []]");
}

#[test]
fn the_line_under_the_board() {
    let fresh = start(3);
    assert!(describe_state(&RULES, &fresh).starts_with("Move the tower to the right peg"));
    assert_eq!(describe_state(&RULES, &pick(&fresh, &[0])), "Disc 1 is up. It can go on the middle or the right peg.");
    let moved = pick(&fresh, &[0, 2]);
    assert_eq!(describe_state(&RULES, &moved), "Disc 1 went from the left peg to the right peg.");
    assert_eq!(
        describe_state(&RULES, &pick(&moved, &[0, 2])),
        "Disc 2 can't go on disc 1: only on a larger disc, or on an empty peg."
    );
    assert_eq!(describe_state(&RULES, &pick(&moved, &[1])), "The middle peg is empty: there's no disc to lift.");
    let stuck = GameState { pegs: vec![vec![3], vec![1], vec![2]], ..start(3) };
    assert_eq!(describe_state(&RULES, &pick(&stuck, &[0])), "Disc 3 is up, but it can't go anywhere. Put it back on the left peg.");
    let solved = click_moves(&fresh, &game::solve(3, 0, 2));
    assert_eq!(describe_state(&RULES, &solved), "The whole tower is on the right peg, after 7 moves.");
    let watching = state::advance_watch(&RULES, &state::watch(&RULES, &fresh), watch_seconds(3) * 1.5);
    assert_eq!(describe_state(&RULES, &watching), "Move 1 of 7: disc 1 from the left peg to the right peg.");
    assert_eq!(
        describe_state(&RULES, &state::toggle_pause(&watching, false)),
        "Paused after move 1 of 7. Press Resume, or P, to go on."
    );
}

#[test]
fn moves_and_pegs_as_text() {
    assert_eq!(describe_moves(&moves(&[(0, 2), (2, 1)])), "Move { from: 0, to: 2 }\nMove { from: 2, to: 1 }\n(2 moves)");
    assert_eq!(describe_moves(&[]), "[] (no moves)");
    assert_eq!(pegs_in_code(&[vec![3], vec![2, 1], vec![]]), "vec![vec![3], vec![2, 1], vec![]]");
}

#[test]
fn odd_pegs_from_a_learner_become_three() {
    assert_eq!(state::three_pegs(vec![vec![3, 2, 1]]), vec![vec![3, 2, 1], vec![], vec![]]);
    assert_eq!(state::three_pegs(vec![vec![1], vec![], vec![], vec![9]]), vec![vec![1], vec![], vec![]]);
}
