//! Boards drawn as text, for the checks in learn/mancala and the tests.
//! Nothing here uses the functions in game.rs, so a check can never be wrong
//! because a step is.

use crate::model::{Board, Player};

/// Builds a board from a drawing that looks like it:
///
/// ```text
///        2   0   5   3   1   4
///    6                          10
///        1   0   1   4   2   0
/// ```
///
/// The top row is purple's pits, 12 to 7 from left to right. The middle row
/// is purple's store, 13, on the left, and green's, 6, on the right. The
/// bottom row is green's pits, 0 to 5. Brackets around a number are ignored.
pub fn board_from(drawing: &str) -> Board {
    let rows: Vec<Vec<u32>> = drawing
        .lines()
        .map(|row| row.replace(['[', ']'], " ").split_whitespace().map(|number| number.parse().unwrap_or(0)).collect::<Vec<u32>>())
        .filter(|row| !row.is_empty())
        .collect();
    let mut board = [0; 14];
    for (index, &stones) in rows[0].iter().enumerate().take(6) {
        board[12 - index] = stones;
    }
    for (index, &stones) in rows[2].iter().enumerate().take(6) {
        board[index] = stones;
    }
    board[13] = rows[1][0];
    board[6] = rows[1][1];
    board
}

/// One pit or store, four characters wide: "  4 ", or "[ 4]" if it's marked.
fn cell(value: u32, marked: bool) -> String {
    if marked { format!("[{value:>2}]") } else { format!(" {value:>2} ") }
}

/// Draws a board the way board_from reads it. marked puts brackets around
/// one pit or store.
pub fn draw_board(board: &Board, marked: Option<usize>) -> String {
    let at = |index: usize| cell(board[index], marked == Some(index));
    let row = |pits: [usize; 6]| format!("    {}", pits.map(at).concat());
    let rows = [row([12, 11, 10, 9, 8, 7]), format!("{}{}{}", at(13), " ".repeat(24), at(6)), row([0, 1, 2, 3, 4, 5])];
    rows.map(|text| text.trim_end().to_owned()).join("\n")
}

/// The number of each pit and store, where its stones would be.
pub fn pit_numbers() -> String {
    draw_board(&std::array::from_fn(|pit| pit as u32), None)
}

fn pits_for(player: Player) -> [usize; 6] {
    if player == Player::Green { [0, 1, 2, 3, 4, 5] } else { [7, 8, 9, 10, 11, 12] }
}

fn store_for(player: Player) -> usize {
    if player == Player::Green { 6 } else { 13 }
}

/// Sows by the rules, without the functions in game.rs: the board after it,
/// and where the last stone landed.
pub fn play_out(board: &Board, pit: usize, player: Player) -> (Board, usize) {
    let mut board = *board;
    let skip = store_for(if player == Player::Green { Player::Purple } else { Player::Green });
    let mut stones = board[pit];
    let mut last = pit;
    board[pit] = 0;
    while stones > 0 {
        last = (last + 1) % 14;
        if last == skip {
            continue;
        }
        board[last] += 1;
        stones -= 1;
    }
    (board, last)
}

/// What sowing a pit does for a player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    /// The last stone lands in their store.
    Again,
    Capture,
    Plain,
}

pub fn move_kind(board: &Board, pit: usize, player: Player) -> MoveKind {
    let (sown, last) = play_out(board, pit, player);
    if last == store_for(player) {
        MoveKind::Again
    } else if pits_for(player).contains(&last) && sown[last] == 1 {
        MoveKind::Capture
    } else {
        MoveKind::Plain
    }
}

/// The pits of player that hold stones.
pub fn pits_with_stones(board: &Board, player: Player) -> Vec<usize> {
    pits_for(player).into_iter().filter(|&pit| board[pit] > 0).collect()
}
