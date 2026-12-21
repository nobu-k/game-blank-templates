//! The logic of Mancala as small functions, in the order in which the
//! exercises in learn/mancala build them up. Each is the solution to one exercise.
//!
//! The board is an array of 14 numbers: the stones in each pit and store.
//!
//! ```text
//!         12  11  10   9   8   7      purple's pits
//!     13                           6
//!          0   1   2   3   4   5      green's pits
//! ```

use crate::model::{Board, PLAYERS, Player, Sowing};

/// The numbers of player's six pits: 0 to 5 for green, 7 to 12 for purple.
pub fn pits_of(player: Player) -> Vec<usize> {
    let first = if player == Player::Green { 0 } else { 7 };
    let mut pits = Vec::new();
    for pit in first..first + 6 {
        pits.push(pit);
    }
    pits
}

/// The number of player's store: 6 for green, 13 for purple.
pub fn store_of(player: Player) -> usize {
    if player == Player::Green { 6 } else { 13 }
}

/// Where player's next stone goes after pit: one further on, 0 after 13,
/// but never into the other player's store.
pub fn next_pit(pit: usize, player: Player) -> usize {
    let other = if player == Player::Green { Player::Purple } else { Player::Green };
    let mut next = (pit + 1) % 14;
    if next == store_of(other) {
        next = (next + 1) % 14;
    }
    next
}

/// player picks up the stones in pit and drops them one at a time into the
/// pits after it. The new board, and where the last stone landed. It owns
/// the board it gets (a copy), so it may change it and give it back.
pub fn sow(board: Board, pit: usize, player: Player) -> Sowing {
    let mut board = board;
    let stones = board[pit];
    board[pit] = 0;
    let mut last = pit;
    for _ in 0..stones {
        last = next_pit(last, player);
        board[last] += 1;
    }
    Sowing { board, last }
}

/// Whether player goes again: their last stone landed in their own store.
pub fn is_extra_turn(last: usize, player: Player) -> bool {
    last == store_of(player)
}

/// The pit across the board from pit: 0 and 12, 1 and 11, … 5 and 7.
pub fn opposite_pit(pit: usize) -> usize {
    12 - pit
}

/// The board after player's last stone landed in last. If that is one of
/// their own pits and it was empty, so it holds only that stone now, the
/// stone and the stones across from it go into their store.
pub fn capture(board: Board, last: usize, player: Player) -> Board {
    if !pits_of(player).contains(&last) || board[last] != 1 {
        return board;
    }
    let across = opposite_pit(last);
    let mut board = board;
    board[store_of(player)] += board[last] + board[across];
    board[last] = 0;
    board[across] = 0;
    board
}

/// Whether the game is over: all the pits on one side are empty.
pub fn is_over(board: &Board) -> bool {
    PLAYERS.iter().any(|&player| pits_of(player).iter().all(|&pit| board[pit] == 0))
}

/// The board after each player puts the stones left in their pits into their store.
pub fn sweep(board: Board) -> Board {
    let mut board = board;
    for player in PLAYERS {
        for pit in pits_of(player) {
            board[store_of(player)] += board[pit];
            board[pit] = 0;
        }
    }
    board
}

/// The player with more stones in their store, or None for a draw.
pub fn winner(board: &Board) -> Option<Player> {
    let green = board[store_of(Player::Green)];
    let purple = board[store_of(Player::Purple)];
    if green == purple {
        None
    } else if green > purple {
        Some(Player::Green)
    } else {
        Some(Player::Purple)
    }
}

/// The computer's pit on Medium, picked at random from the pits whose last
/// stone lands in its store. If there are none, from the pits that capture,
/// and if there are none of those either, from all pits with stones. None
/// when player has no stones left to sow. random is from 0 up to, but not
/// including, 1.
pub fn choose_move(board: &Board, player: Player, random: f64) -> Option<usize> {
    let pits: Vec<usize> = pits_of(player).into_iter().filter(|&pit| board[pit] > 0).collect();
    let store = store_of(player);
    let again: Vec<usize> = pits.iter().copied().filter(|&pit| is_extra_turn(sow(*board, pit, player).last, player)).collect();
    let captures: Vec<usize> = pits
        .iter()
        .copied()
        .filter(|&pit| {
            let sown = sow(*board, pit, player);
            capture(sown.board, sown.last, player)[store] > sown.board[store]
        })
        .collect();
    let choices = if !again.is_empty() {
        again
    } else if !captures.is_empty() {
        captures
    } else {
        pits
    };
    choices.get((random * choices.len() as f64) as usize).copied()
}
