//! Puts the step functions together into a game that can be played.
//! Every function here that needs a rule takes the rules: the table of step functions.

use crate::Rules;
use crate::model::{Board, EMPTY_BOARD, GameState, LINES, Level, Line, Mark, Opponent, Score, Tally};

pub fn other_mark(mark: Mark) -> Mark {
    if mark == Mark::X { Mark::O } else { Mark::X }
}

pub fn opponent_of(players: u8, level: Level) -> Opponent {
    match (players, level) {
        (2, _) => Opponent::Friend,
        (_, Level::Easy) => Opponent::Easy,
        (_, Level::Medium) => Opponent::Medium,
        (_, Level::Hard) => Opponent::Hard,
    }
}

pub fn is_over(rules: &Rules, board: &Board) -> bool {
    (rules.winner)(board).is_some() || (rules.is_full)(board)
}

/// Every line with three in a row: usually none, at most two.
pub fn lit_lines(rules: &Rules, board: &Board) -> Vec<Line> {
    LINES.into_iter().filter(|&line| (rules.three_in_a_row)(board, line)).collect()
}

pub fn start_game(players: u8, level: Level, tally: Tally) -> GameState {
    GameState { players, level, board: EMPTY_BOARD, last_move: None, tally }
}

/// The score with the result of this board added, if its game is over.
fn add_result(rules: &Rules, score: Score, board: &Board) -> Score {
    match (rules.winner)(board) {
        Some(Mark::X) => Score { x: score.x + 1, ..score },
        Some(Mark::O) => Score { o: score.o + 1, ..score },
        None if (rules.is_full)(board) => Score { draws: score.draws + 1, ..score },
        None => score,
    }
}

/// The state after the player whose turn it is puts a mark on square.
pub fn place(rules: &Rules, state: &GameState, square: usize) -> GameState {
    if is_over(rules, &state.board) {
        return *state;
    }
    let board = (rules.place_mark)(state.board, square, (rules.next_mark)(&state.board));
    if board == state.board {
        return *state;
    }
    let opponent = opponent_of(state.players, state.level) as usize;
    let mut tally = state.tally;
    tally[opponent] = add_result(rules, tally[opponent], &board);
    GameState { board, last_move: Some(square), tally, ..*state }
}

pub fn new_game(state: &GameState) -> GameState {
    start_game(state.players, state.level, state.tally)
}

pub fn choose_players(state: &GameState, players: u8) -> GameState {
    start_game(players, state.level, state.tally)
}

pub fn choose_level(state: &GameState, level: Level) -> GameState {
    start_game(state.players, level, state.tally)
}

/// The free squares where mark does best if both play perfectly after it.
pub fn best_squares(rules: &Rules, board: &Board, mark: Mark) -> Vec<usize> {
    let squares = (rules.empty_squares)(board);
    let scores: Vec<i32> = squares.iter().map(|&square| (rules.minimax)(&(rules.place_mark)(*board, square, mark), mark)).collect();
    let Some(&best) = scores.iter().max() else { return Vec::new() };
    squares.into_iter().zip(scores).filter(|&(_, score)| score == best).map(|(square, _)| square).collect()
}

/// The square for the computer's next mark, or None if it finds none.
/// random is from 0 up to, but not including, 1, for picking among squares.
///
/// - Easy: any free square.
/// - Medium: a square that wins, else one that blocks a win, else any.
/// - Hard: a square that wins, else one of the best squares by minimax.
pub fn computer_move(rules: &Rules, board: &Board, level: Level, random: f64) -> Option<usize> {
    let pick = |squares: Vec<usize>| squares.get((random * squares.len() as f64) as usize).copied();
    let mark = (rules.next_mark)(board);
    if level == Level::Easy {
        return pick((rules.empty_squares)(board));
    }
    if let Some(win) = (rules.winning_move)(board, mark) {
        return Some(win);
    }
    if level == Level::Hard {
        return pick(best_squares(rules, board, mark));
    }
    (rules.winning_move)(board, other_mark(mark)).or_else(|| pick((rules.empty_squares)(board)))
}
