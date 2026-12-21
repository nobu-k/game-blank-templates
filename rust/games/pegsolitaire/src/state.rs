//! Puts the step functions together into a game that can be played.
//! Every function here takes the rules: the table of step functions.

use crate::Rules;
use crate::model::{Board, CENTER, Cell, GameState, SIZE};

/// Every cell of the grid, row by row from the top, on the board or not.
pub fn grid() -> impl Iterator<Item = Cell> {
    (0..SIZE * SIZE).map(|index| Cell { col: index % SIZE, row: index / SIZE })
}

pub fn is_in_grid(cell: Cell) -> bool {
    (0..SIZE).contains(&cell.col) && (0..SIZE).contains(&cell.row)
}

/// The board at the start: a peg in every hole but the center.
pub fn create_board(rules: &Rules) -> Board {
    (0..SIZE).map(|row| (0..SIZE).map(|col| (rules.is_on_board)(Cell { col, row }) && Cell { col, row } != CENTER).collect()).collect()
}

pub fn start_game(rules: &Rules, best: Option<usize>) -> GameState {
    GameState { history: vec![create_board(rules)], picked: None, best, is_record: false }
}

pub fn current_board(state: &GameState) -> &Board {
    state.history.last().expect("a game always has a board")
}

/// Whether a board has a hole at every cell of the grid, so jump can't index
/// outside it.
fn is_whole(board: &Board) -> bool {
    board.len() == SIZE as usize && board.iter().all(|pegs| pegs.len() == SIZE as usize)
}

/// The state after the peg at from jumps to to, or None if it can't.
pub fn try_jump(rules: &Rules, state: &GameState, from: Cell, to: Cell) -> Option<GameState> {
    let board = current_board(state);
    if !is_in_grid(from) || !is_in_grid(to) || !is_whole(board) || !(rules.can_jump)(board, from, to) {
        return None;
    }
    let next = (rules.jump)(board.clone(), from, to);
    let is_over = !(rules.any_jump_left)(&next);
    let pegs = (rules.pegs_left)(&next);
    let is_record = is_over && state.best.is_none_or(|best| pegs < best);
    // A peg that can jump again stays picked, so it can go on.
    let picked = (!is_over && !(rules.jumps_from)(&next, to).is_empty()).then_some(to);
    let mut history = state.history.clone();
    history.push(next);
    Some(GameState { history, picked, best: if is_record { Some(pegs) } else { state.best }, is_record })
}

/// A click or Enter on cell: picks the peg there, or jumps the picked peg to
/// the hole there. Any other hole lets go of the picked peg.
pub fn pick(rules: &Rules, state: &GameState, cell: Cell) -> GameState {
    let board = current_board(state);
    if !(rules.any_jump_left)(board) {
        return state.clone();
    }
    if (rules.peg_at)(board, cell) {
        return GameState { picked: Some(cell), ..state.clone() };
    }
    let Some(picked) = state.picked else { return state.clone() };
    try_jump(rules, state, picked, cell).unwrap_or_else(|| GameState { picked: None, ..state.clone() })
}

pub fn let_go(state: &GameState) -> GameState {
    GameState { picked: None, ..state.clone() }
}

pub fn undo(rules: &Rules, state: &GameState) -> GameState {
    let history = (rules.undo)(state.history.clone());
    // Never without a board, whatever undo gives back.
    if history.is_empty() || history.len() == state.history.len() {
        return state.clone();
    }
    GameState { history, picked: None, is_record: false, ..state.clone() }
}

pub fn restart(state: &GameState) -> GameState {
    GameState { history: state.history[..1].to_vec(), picked: None, is_record: false, ..state.clone() }
}
