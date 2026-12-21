//! Puts the step functions together into a game that can be played.
//! Every function here that needs a rule takes the rules: the table of step
//! functions. A step that isn't finished yet can return any number, so what
//! comes back is checked before the game indexes with it.

use crate::Rules;
use crate::model::{Board, Frame, FrameKind, GameState, Level, Match, Move, PITS, PLAYERS, Player, START_STONES};

/// Every stone in the game: no move can sow more.
pub const ALL_STONES: u32 = 2 * PITS as u32 * START_STONES;

pub fn other_player(player: Player) -> Player {
    if player == Player::Green { Player::Purple } else { Player::Green }
}

/// Whether index is a pit or store on the board.
pub fn is_spot(index: usize) -> bool {
    index < 14
}

/// The stones in a pit or store, or 0 if index is off the board.
pub fn stones_in(board: &Board, index: usize) -> u32 {
    board.get(index).copied().unwrap_or(0)
}

/// Four stones in every pit, and none in the stores.
pub fn start_board() -> Board {
    std::array::from_fn(|index| if index == 6 || index == 13 { 0 } else { START_STONES })
}

/// A new game, which green begins.
pub fn new_game() -> GameState {
    GameState { board: start_board(), turn: Player::Green }
}

pub fn start_match(players: u8, level: Level) -> Match {
    Match { players, level, game: new_game(), last_move: None, frames: Vec::new(), frame: 0 }
}

/// The pits of player, as far as pits_of knows them so far.
pub fn own_pits(rules: &Rules, player: Player) -> Vec<usize> {
    (rules.pits_of)(player).into_iter().filter(|&pit| is_spot(pit)).collect()
}

/// The pits that player can sow: their own pits that hold stones.
pub fn playable_pits(rules: &Rules, board: &Board, player: Player) -> Vec<usize> {
    own_pits(rules, player).into_iter().filter(|&pit| stones_in(board, pit) > 0).collect()
}

pub fn is_over(rules: &Rules, board: &Board) -> bool {
    (rules.is_over)(board)
}

/// Whether the player whose turn it is can sow pit now.
pub fn can_sow(rules: &Rules, game: &GameState, pit: usize) -> bool {
    !is_over(rules, &game.board) && playable_pits(rules, &game.board, game.turn).contains(&pit)
}

/// The player whose store index is, as store_of says, if any.
pub fn store_owner(rules: &Rules, index: usize) -> Option<Player> {
    PLAYERS.into_iter().find(|&player| (rules.store_of)(player) == index)
}

/// A copy of board with stones in pit.
fn with_stones(board: &Board, pit: usize, stones: u32) -> Board {
    let mut copy = *board;
    copy[pit] = stones;
    copy
}

/// The pits and stores that hold fewer stones in after than in before.
fn emptied(before: &Board, after: &Board) -> Vec<usize> {
    (0..14).filter(|&index| after[index] < before[index]).collect()
}

/// How many stones the pits in pits lost from before to after.
fn stones_moved(before: &Board, after: &Board, pits: &[usize]) -> u32 {
    pits.iter().map(|&pit| before[pit].saturating_sub(after[pit])).sum()
}

/// The pictures of a move: the stones picked up, then the board after each
/// stone, by sowing one stone, then two, and so on. That shows the sowing
/// just as sow does it. Then a capture and a sweep, if there are any.
pub fn frames_of(rules: &Rules, board: &Board, pit: usize, player: Player, sown: &Board, captured: &Board, last_board: &Board) -> Vec<Frame> {
    let stones = stones_in(board, pit);
    if stones > ALL_STONES || !is_spot(pit) {
        return Vec::new();
    }
    let mut frames = vec![Frame { kind: FrameKind::Pick, board: with_stones(board, pit, 0), hand: pit, holding: stones, taken: Vec::new() }];
    for dropped in 1..=stones {
        let step = (rules.sow)(with_stones(board, pit, dropped), pit, player);
        frames.push(Frame { kind: FrameKind::Drop, board: step.board, hand: step.last, holding: stones - dropped, taken: Vec::new() });
    }
    let hand = frames.last().map_or(pit, |frame| frame.hand);
    let captured_pits = emptied(sown, captured);
    if !captured_pits.is_empty() {
        frames.push(Frame { kind: FrameKind::Capture, board: *captured, hand, holding: 0, taken: captured_pits });
    }
    let swept_pits = emptied(captured, last_board);
    if !swept_pits.is_empty() {
        frames.push(Frame { kind: FrameKind::Sweep, board: *last_board, hand, holding: 0, taken: swept_pits });
    }
    frames
}

/// The player whose turn it is sows pit: the game after it, what happened,
/// and the pictures that show it happening.
pub fn play_move(rules: &Rules, game: &GameState, pit: usize) -> (GameState, Move, Vec<Frame>) {
    let (board, player) = (game.board, game.turn);
    let sowing = (rules.sow)(board, pit, player);
    let (sown, last) = (sowing.board, sowing.last);
    let captured = (rules.capture)(sown, last, player);
    let again = (rules.is_extra_turn)(last, player);
    let over = is_over(rules, &captured);
    let final_board = if over { (rules.sweep)(captured) } else { captured };
    let captured_pits = emptied(&sown, &captured);
    let swept_pits = emptied(&captured, &final_board);
    let played = Move {
        player,
        pit,
        stones: stones_in(&board, pit),
        last,
        again: again && !over,
        captured: stones_moved(&sown, &captured, &captured_pits),
        swept: stones_moved(&captured, &final_board, &swept_pits),
    };
    let turn = if again || over { player } else { other_player(player) };
    let frames = frames_of(rules, &board, pit, player, &sown, &captured, &final_board);
    (GameState { board: final_board, turn }, played, frames)
}

/// Whether the pictures of the latest move are still being shown.
pub fn is_showing(current: &Match) -> bool {
    current.frame < current.frames.len()
}

/// The player whose turn it is sows pit, if they can. A move waits until the
/// one before it has been shown.
pub fn sow_pit(rules: &Rules, current: &Match, pit: usize, animate: bool) -> Match {
    if is_showing(current) || !can_sow(rules, &current.game, pit) {
        return current.clone();
    }
    let (game, played, frames) = play_move(rules, &current.game, pit);
    Match { game, last_move: Some(played), frames: if animate { frames } else { Vec::new() }, frame: 0, ..current.clone() }
}

/// On to the next picture of the move.
pub fn tick(current: &Match) -> Match {
    let mut next = current.clone();
    if is_showing(current) {
        next.frame += 1;
    }
    next
}

pub fn new_match(current: &Match) -> Match {
    start_match(current.players, current.level)
}

pub fn choose_players(current: &Match, players: u8) -> Match {
    start_match(players, current.level)
}

pub fn choose_level(current: &Match, level: Level) -> Match {
    start_match(current.players, level)
}

/// How long a picture of a move stays, in seconds.
pub fn frame_duration(frame: &Frame, stones: u32) -> f32 {
    match frame.kind {
        FrameKind::Pick => 0.32,
        // Quicker when there are many stones to sow.
        FrameKind::Drop => (2600.0 / stones.max(1) as f32).clamp(90.0, 260.0).round() / 1000.0,
        FrameKind::Capture => 0.75,
        FrameKind::Sweep => 0.9,
    }
}

/// The pit the computer sows next, or None if it finds none. random is from
/// 0 up to, but not including, 1.
///
/// - Easy: any pit with stones.
/// - Medium: one that gives it another turn, else one that captures (see
///   choose_move).
pub fn computer_move(rules: &Rules, board: &Board, player: Player, level: Level, random: f64) -> Option<usize> {
    if level == Level::Medium {
        return (rules.choose_move)(board, player, random);
    }
    let pits = playable_pits(rules, board, player);
    pits.get((random * pits.len() as f64) as usize).copied()
}
