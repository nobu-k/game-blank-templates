//! Puts the step functions together into a game that can be played.
//! Every function here that needs a rule takes the rules: the table of step functions.

use crate::Rules;
use crate::model::{Board, Cell, DRAW_TURNS, GameState, LastMove, Level, Move, Piece, Player, SIZE};

pub fn other_player(player: Player) -> Player {
    if player == Player::Yellow { Player::Blue } else { Player::Yellow }
}

pub fn is_on_board(cell: Cell) -> bool {
    let size = SIZE as i32;
    (0..size).contains(&cell.col) && (0..size).contains(&cell.row)
}

/// Every cell of the board, row by row from the top.
pub fn cells() -> impl Iterator<Item = Cell> {
    (0..SIZE as i32).flat_map(|row| (0..SIZE as i32).map(move |col| Cell { col, row }))
}

/// The piece on a square, read straight from the board so that it shows even
/// before piece_at works. None off the board.
pub fn square_at(board: &Board, cell: Cell) -> Option<Piece> {
    if is_on_board(cell) { board[cell.row as usize][cell.col as usize] } else { None }
}

pub fn has_pieces(board: &Board, player: Player) -> bool {
    board.iter().flatten().flatten().any(|piece| piece.player == player)
}

/// Whether a move stays on the board, so that apply_move can make it.
fn is_on_board_move(mv: &Move) -> bool {
    is_on_board(mv.from) && is_on_board(mv.to) && mv.captured.is_none_or(is_on_board)
}

/// Moves off the board, from a learner's functions, are left out.
fn on_board(moves: Vec<Move>) -> Vec<Move> {
    moves.into_iter().filter(is_on_board_move).collect()
}

pub fn start_game(rules: &Rules, players: u8, level: Level) -> GameState {
    GameState {
        players,
        level,
        board: (rules.start_board)(),
        turn: Player::Yellow,
        chain: None,
        picked: None,
        last_move: None,
        quiet_turns: 0,
    }
}

pub fn is_computers_turn(state: &GameState) -> bool {
    state.players == 1 && state.turn == Player::Blue
}

/// Whether the game has ended in a draw.
pub fn is_draw(state: &GameState) -> bool {
    state.quiet_turns >= DRAW_TURNS
}

/// The winner, or None while the game goes on or ended in a draw.
pub fn winner_of(rules: &Rules, state: &GameState) -> Option<Player> {
    if state.chain.is_some() || is_draw(state) {
        return None;
    }
    (rules.winner)(&state.board, state.turn)
}

pub fn is_over(rules: &Rules, state: &GameState) -> bool {
    is_draw(state) || winner_of(rules, state).is_some()
}

pub fn jumps_of(rules: &Rules, board: &Board, cell: Cell) -> Vec<Move> {
    on_board((rules.jumps_from)(board, cell))
}

pub fn legal_moves(rules: &Rules, board: &Board, player: Player) -> Vec<Move> {
    on_board((rules.legal_moves)(board, player))
}

/// The moves the player whose turn it is may make now: only more jumps with
/// the same piece in the middle of a jump, else every legal move.
pub fn current_moves(rules: &Rules, state: &GameState) -> Vec<Move> {
    if is_over(rules, state) {
        return Vec::new();
    }
    match state.chain {
        Some(chain) => jumps_of(rules, &state.board, chain),
        None => legal_moves(rules, &state.board, state.turn),
    }
}

fn find_move(moves: &[Move], from: Cell, to: Cell) -> Option<Move> {
    moves.iter().find(|mv| mv.from == from && mv.to == to).copied()
}

/// Makes mv for the player whose turn it is. After a jump, the same piece goes
/// on jumping while it can, unless it has just been crowned. Otherwise the
/// turn goes to the other player. mv must be on the board.
pub fn play(rules: &Rules, state: &GameState, mv: Move) -> GameState {
    let (board, turn) = (&state.board, state.turn);
    let piece = (rules.piece_at)(board, mv.from);
    let after = (rules.apply_move)(*board, mv);
    let now = (rules.piece_at)(&after, mv.to);
    let crowned = piece.is_some_and(|piece| !piece.is_king) && now.is_some_and(|now| now.is_king);
    let goes_on = mv.captured.is_some() && !crowned && !jumps_of(rules, &after, mv.to).is_empty();
    let is_quiet = mv.captured.is_none() && piece.is_some_and(|piece| piece.is_king);
    let count = state.last_move.map_or(0, |last| last.count) + 1;
    GameState {
        board: after,
        turn: if goes_on { turn } else { other_player(turn) },
        chain: goes_on.then_some(mv.to),
        picked: goes_on.then_some(mv.to),
        last_move: Some(LastMove { player: turn, mv, taken: mv.captured.and_then(|cell| (rules.piece_at)(board, cell)), crowned, count }),
        quiet_turns: if is_quiet { state.quiet_turns + 1 } else { 0 },
        ..*state
    }
}

/// A click or Enter on cell: picks up the piece there, or moves the picked
/// piece there. Anywhere else puts the picked piece down.
pub fn pick(rules: &Rules, state: &GameState, cell: Cell) -> GameState {
    if is_computers_turn(state) || is_over(rules, state) || !is_on_board(cell) {
        return *state;
    }
    if let Some(picked) = state.picked
        && let Some(mv) = find_move(&current_moves(rules, state), picked, cell)
    {
        return play(rules, state, mv);
    }
    if state.chain.is_some() {
        return *state;
    }
    if (rules.piece_at)(&state.board, cell).is_some_and(|piece| piece.player == state.turn) {
        return GameState { picked: Some(cell), ..*state };
    }
    GameState { picked: None, ..*state }
}

/// A piece dragged from one square and dropped on another.
pub fn drop(rules: &Rules, state: &GameState, from: Cell, to: Cell) -> GameState {
    if is_computers_turn(state) || is_over(rules, state) || !is_on_board(from) {
        return *state;
    }
    if state.chain.is_some_and(|chain| chain != from) {
        return *state;
    }
    if let Some(mv) = find_move(&current_moves(rules, state), from, to) {
        return play(rules, state, mv);
    }
    if (rules.piece_at)(&state.board, from).is_some_and(|piece| piece.player == state.turn) {
        return GameState { picked: Some(from), ..*state };
    }
    *state
}

/// Puts the picked piece down, unless it's in the middle of a jump.
pub fn let_go(state: &GameState) -> GameState {
    if state.chain.is_some() { *state } else { GameState { picked: None, ..*state } }
}

/// The computer makes mv, if it's a move it may make now.
pub fn computer(rules: &Rules, state: &GameState, mv: Move) -> GameState {
    if !is_computers_turn(state) {
        return *state;
    }
    match find_move(&current_moves(rules, state), mv.from, mv.to) {
        Some(found) => play(rules, state, found),
        None => *state,
    }
}

pub fn new_game(rules: &Rules, state: &GameState) -> GameState {
    start_game(rules, state.players, state.level)
}

pub fn choose_players(rules: &Rules, state: &GameState, players: u8) -> GameState {
    start_game(rules, players, state.level)
}

pub fn choose_level(rules: &Rules, state: &GameState, level: Level) -> GameState {
    start_game(rules, state.players, level)
}

/// The computer's next move, or None if it finds none. random is from 0 up
/// to, but not including, 1, for picking among moves.
///
/// - Easy: any legal move.
/// - Medium: the move choose_move picks, which looks one move ahead.
///
/// In the middle of a jump, both go on jumping, Medium preferring a jump after
/// which the piece can jump again.
pub fn computer_move(rules: &Rules, state: &GameState, random: f64) -> Option<Move> {
    let pick = |moves: Vec<Move>| moves.get((random * moves.len() as f64) as usize).copied();
    let board = &state.board;
    if let Some(chain) = state.chain {
        let jumps = jumps_of(rules, board, chain);
        let go_on: Vec<Move> = jumps.iter().copied().filter(|&jump| !jumps_of(rules, &(rules.apply_move)(*board, jump), jump.to).is_empty()).collect();
        return pick(if state.level == Level::Medium && !go_on.is_empty() { go_on } else { jumps });
    }
    match state.level {
        Level::Easy => pick(legal_moves(rules, board, state.turn)),
        Level::Medium => (rules.choose_move)(board, state.turn, random).filter(is_on_board_move),
    }
}
