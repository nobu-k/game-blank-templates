//! Puts the step functions together into a game that can be played.
//! Every function here that needs a rule takes the rules: the table of step functions.

use std::collections::HashSet;

use crate::Rules;
use crate::model::{Board, COLS, Cell, DIRECTIONS, Disc, EMPTY_BOARD, GameState, LastMove, Level, Opponent, ROWS, Score, Tally};

/// How many discs ahead the computer looks on Hard, its own next included.
pub const HARD_DEPTH: u32 = 5;

pub fn other_disc(disc: Disc) -> Disc {
    if disc == Disc::Red { Disc::Yellow } else { Disc::Red }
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

/// Whether a cell is on the board.
pub fn on_board(cell: Cell) -> bool {
    (0..COLS as i32).contains(&cell.col) && (0..ROWS as i32).contains(&cell.row)
}

/// Every cell that is part of four in a row: usually none.
pub fn lit_cells(rules: &Rules, board: &Board) -> HashSet<Cell> {
    let mut lit = HashSet::new();
    for row in 0..ROWS as i32 {
        for col in 0..COLS as i32 {
            for direction in DIRECTIONS {
                lit.extend((rules.line_of_four)(board, Cell { col, row }, direction).into_iter().filter(|&cell| on_board(cell)));
            }
        }
    }
    lit
}

pub fn start_game(players: u8, level: Level, tally: Tally) -> GameState {
    GameState { players, level, board: EMPTY_BOARD, last_move: None, tally }
}

/// The score with the result of this board added, if its game is over.
fn add_result(rules: &Rules, score: Score, board: &Board) -> Score {
    match (rules.winner)(board).map(|won| won.disc) {
        Some(Disc::Red) => Score { red: score.red + 1, ..score },
        Some(Disc::Yellow) => Score { yellow: score.yellow + 1, ..score },
        None if (rules.is_full)(board) => Score { draws: score.draws + 1, ..score },
        None => score,
    }
}

/// The state after the player whose turn it is drops a disc into col.
pub fn drop(rules: &Rules, state: &GameState, col: usize) -> GameState {
    if is_over(rules, &state.board) {
        return *state;
    }
    let disc = (rules.next_disc)(&state.board);
    let board = (rules.drop_disc)(state.board, col, disc);
    if board == state.board {
        return *state;
    }
    let opponent = opponent_of(state.players, state.level) as usize;
    let mut tally = state.tally;
    tally[opponent] = add_result(rules, tally[opponent], &board);
    GameState { board, last_move: Some(LastMove { col, disc }), tally, ..*state }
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

/// The columns where disc does best if both play well for depth discs, this
/// one included, and how well that is: 1, 0 or -1.
pub fn best_columns(rules: &Rules, board: &Board, disc: Disc, depth: u32) -> (Vec<usize>, i32) {
    let columns = (rules.valid_columns)(board);
    let results: Vec<i32> =
        columns.iter().map(|&col| (rules.minimax)(&(rules.drop_disc)(*board, col, disc), disc, depth.saturating_sub(1))).collect();
    let Some(&result) = results.iter().max() else { return (Vec::new(), 0) };
    (columns.into_iter().zip(results).filter(|&(_, each)| each == result).map(|(col, _)| col).collect(), result)
}

/// The columns nearest to the middle, where most lines of four pass.
pub fn middle_most(columns: &[usize]) -> Vec<usize> {
    let distance = |col: usize| (2 * col).abs_diff(COLS - 1);
    let Some(nearest) = columns.iter().map(|&col| distance(col)).min() else { return Vec::new() };
    columns.iter().copied().filter(|&col| distance(col) == nearest).collect()
}

/// The column for the computer's next disc, or None if it finds none.
/// random is from 0 up to, but not including, 1, for picking among columns.
///
/// - Easy: any column with room.
/// - Medium: a column that wins, else one that blocks a win, else any.
/// - Hard: a column that wins, else one of the best by minimax, nearest to
///   the middle. When every column loses, it blocks where it can.
pub fn computer_move(rules: &Rules, board: &Board, level: Level, random: f64) -> Option<usize> {
    let pick = |columns: Vec<usize>| columns.get((random * columns.len() as f64) as usize).copied();
    let disc = (rules.next_disc)(board);
    if level == Level::Easy {
        return pick((rules.valid_columns)(board));
    }
    if let Some(win) = (rules.winning_column)(board, disc) {
        return Some(win);
    }
    let block = (rules.winning_column)(board, other_disc(disc));
    if level == Level::Hard {
        let (columns, result) = best_columns(rules, board, disc, HARD_DEPTH);
        if result == -1 && block.is_some() {
            return block;
        }
        return pick(middle_most(&columns));
    }
    block.or_else(|| pick((rules.valid_columns)(board)))
}
