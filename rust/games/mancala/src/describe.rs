//! Words for players, pits and stones, for the text under the board.

use crate::model::Player;

pub fn player_name(player: Player) -> &'static str {
    match player {
        Player::Green => "Green",
        Player::Purple => "Purple",
    }
}

/// Such as "1 stone" or "4 stones".
pub fn stone_count(count: u32) -> String {
    format!("{count} {}", if count == 1 { "stone" } else { "stones" })
}

/// Pits are numbered 1 to 6 on each side, in the order the stones go round,
/// so pit 6 is the one next to its player's store.
pub fn pit_number(pit: usize) -> usize {
    if pit < 7 { pit + 1 } else { pit - 6 }
}
