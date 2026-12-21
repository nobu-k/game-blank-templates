//! Puts the step functions together into a game that can be played.
//! Every function here that needs a rule takes the rules: the table of step functions.

use crate::Rules;
use crate::model::{Board, Cell, EMPTY_BOARD, GameState, Level, Move, Player, SIZE};

pub fn other_player(player: Player) -> Player {
    if player == Player::Yellow { Player::Purple } else { Player::Yellow }
}

pub fn is_on_board(cell: Cell) -> bool {
    let size = SIZE as i32;
    (0..size).contains(&cell.col) && (0..size).contains(&cell.row)
}

/// An empty board with two discs of each player crossed in the middle.
pub fn start_board() -> Board {
    let mut board = EMPTY_BOARD;
    let middle = SIZE / 2;
    board[middle - 1][middle - 1] = Some(Player::Purple);
    board[middle - 1][middle] = Some(Player::Yellow);
    board[middle][middle - 1] = Some(Player::Yellow);
    board[middle][middle] = Some(Player::Purple);
    board
}

pub fn start_game(players: u8, level: Level) -> GameState {
    GameState { players, level, board: start_board(), turn: Some(Player::Yellow), last_move: None, passed: None }
}

pub fn is_legal(rules: &Rules, board: &Board, cell: Cell, player: Player) -> bool {
    (rules.legal_moves)(board, player).contains(&cell)
}

/// The discs a disc on cell flips, leaving out any cells off the board.
pub fn flips(rules: &Rules, board: &Board, cell: Cell, player: Player) -> Vec<Cell> {
    (rules.flips_for)(board, cell, player).into_iter().filter(|&flip| is_on_board(flip)).collect()
}

/// The board after player puts a disc on cell and flips what it traps.
pub fn play(rules: &Rules, board: &Board, cell: Cell, player: Player) -> Board {
    let mut cells = vec![cell];
    cells.extend(flips(rules, board, cell, player));
    (rules.place_discs)(*board, &cells, player)
}

/// The state after the player whose turn it is puts a disc on cell.
pub fn place(rules: &Rules, state: &GameState, cell: Cell) -> GameState {
    let Some(turn) = state.turn else { return state.clone() };
    if !is_on_board(cell) || !is_legal(rules, &state.board, cell, turn) {
        return state.clone();
    }
    let flipped = flips(rules, &state.board, cell, turn);
    let mut cells = vec![cell];
    cells.extend(&flipped);
    let board = (rules.place_discs)(state.board, &cells, turn);
    if board == state.board {
        return state.clone();
    }
    let next_turn = (rules.next_player)(&board, turn);
    GameState {
        board,
        turn: next_turn,
        last_move: Some(Move { player: turn, cell, flipped }),
        passed: if next_turn == Some(turn) { Some(other_player(turn)) } else { None },
        ..state.clone()
    }
}

pub fn new_game(state: &GameState) -> GameState {
    start_game(state.players, state.level)
}

pub fn choose_players(state: &GameState, players: u8) -> GameState {
    start_game(players, state.level)
}

pub fn choose_level(state: &GameState, level: Level) -> GameState {
    start_game(state.players, level)
}

/// What square_value says about every square, row by row.
pub fn square_values(rules: &Rules) -> [[i32; SIZE]; SIZE] {
    std::array::from_fn(|row| std::array::from_fn(|col| (rules.square_value)(Cell { col: col as i32, row: row as i32 })))
}

/// The values of the squares that player holds, minus those of the squares
/// the other player holds.
pub fn position_score(values: &[[i32; SIZE]; SIZE], board: &Board, player: Player) -> i32 {
    let mut score = 0;
    for (squares, values) in board.iter().zip(values) {
        for (square, value) in squares.iter().zip(values) {
            match square {
                Some(piece) if *piece == player => score += value,
                Some(_) => score -= value,
                None => {}
            }
        }
    }
    score
}

/// The cell for the computer's next disc, or None if it finds none. random
/// is from 0 up to, but not including, 1, for picking among moves.
///
/// - Easy: any move.
/// - Medium: the move that flips the most discs.
/// - Hard: the move after which it holds the best squares, as square_value
///   rates them, even after the other player's best answer. Of equally good
///   moves, one that leaves the other player the fewest moves.
pub fn computer_move(rules: &Rules, board: &Board, player: Player, level: Level, random: f64) -> Option<Cell> {
    let pick = |cells: Vec<Cell>| cells.get((random * cells.len() as f64) as usize).copied();
    // Moves off the board, from a learner's legal_moves, are left out.
    let on_board = |cells: Vec<Cell>| -> Vec<Cell> { cells.into_iter().filter(|&cell| is_on_board(cell)).collect() };
    let moves = on_board((rules.legal_moves)(board, player));
    match level {
        Level::Easy => return pick(moves),
        Level::Medium => return (rules.most_flips)(board, player),
        Level::Hard => {}
    }

    let other = other_player(player);
    let values = square_values(rules);
    let rated: Vec<(Cell, i32, usize)> = moves
        .into_iter()
        .map(|cell| {
            let after = play(rules, board, cell, player);
            let replies = on_board((rules.legal_moves)(&after, other));
            let score = replies
                .iter()
                .map(|&reply| position_score(&values, &play(rules, &after, reply, other), player))
                .min()
                .unwrap_or_else(|| position_score(&values, &after, player));
            (cell, score, replies.len())
        })
        .collect();
    let best_score = rated.iter().map(|&(_, score, _)| score).max()?;
    let fewest = rated.iter().filter(|&&(_, score, _)| score == best_score).map(|&(_, _, replies)| replies).min()?;
    pick(rated.into_iter().filter(|&(_, score, replies)| score == best_score && replies == fewest).map(|(cell, _, _)| cell).collect())
}
