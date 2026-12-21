//! Puts the step functions together into a game that can be played.
//! Every function here that needs a rule takes the rules: the table of step functions.

use crate::Rules;
use crate::drawing::owner_at;
use crate::geometry::on_board;
use crate::model::{GameState, Level, Line, Match, Move, Owners, Player};

pub fn other_player(player: Player) -> Player {
    if player == Player::Blue { Player::Red } else { Player::Blue }
}

/// A board of size × size boxes without lines, and blue to begin.
pub fn new_game(size: i32) -> GameState {
    let side = usize::try_from(size).unwrap_or(0);
    GameState { size, lines: Vec::new(), owners: vec![vec![None; side]; side], turn: Player::Blue }
}

pub fn start_match(players: u8, level: Level, size: i32) -> Match {
    Match { players, level, size, game: new_game(size), moves: Vec::new() }
}

pub fn new_match(current: &Match) -> Match {
    start_match(current.players, current.level, current.size)
}

pub fn choose_players(current: &Match, players: u8) -> Match {
    start_match(players, current.level, current.size)
}

pub fn choose_level(current: &Match, level: Level) -> Match {
    start_match(current.players, level, current.size)
}

pub fn choose_size(current: &Match, size: i32) -> Match {
    start_match(current.players, current.level, size)
}

/// How many boxes have an owner in after but had none in before.
pub fn count_taken(before: &Owners, after: &Owners) -> usize {
    let mut taken = 0;
    for (row, owners) in before.iter().enumerate() {
        for (col, owner) in owners.iter().enumerate() {
            if owner.is_none() && owner_at(after, row as i32, col as i32).is_some() {
                taken += 1;
            }
        }
    }
    taken
}

/// The match after the player whose turn it is draws line, or the same match
/// if that line can't be drawn now.
pub fn draw(rules: &Rules, current: &Match, line: Line) -> Match {
    let game = &current.game;
    if (rules.is_over)(game) || !on_board(line, game.size) || (rules.is_drawn)(&game.lines, line) {
        return current.clone();
    }
    let next = (rules.draw_line)(game.clone(), line);
    let taken = count_taken(&game.owners, &next.owners);
    let mut moves = current.moves.clone();
    moves.push(Move { line, player: game.turn, taken });
    Match { game: next, moves, ..current.clone() }
}

/// The line the computer draws next, or None if it finds none.
/// random is from 0 up to, but not including, 1, for picking among lines.
///
/// - Easy: any free line.
/// - Medium: a line that takes a box, else one that gives none away (see
///   choose_line).
pub fn computer_line(rules: &Rules, game: &GameState, level: Level, random: f64) -> Option<Line> {
    if level == Level::Medium {
        return (rules.choose_line)(game, random);
    }
    let free: Vec<Line> = (rules.all_lines)(game.size).into_iter().filter(|&line| !(rules.is_drawn)(&game.lines, line)).collect();
    free.get((random * free.len() as f64) as usize).copied()
}

/// The player with more boxes, or None for a draw.
pub fn winner_of(rules: &Rules, game: &GameState) -> Option<Player> {
    let scores = (rules.scores)(&game.owners);
    match scores.blue.cmp(&scores.red) {
        std::cmp::Ordering::Equal => None,
        std::cmp::Ordering::Greater => Some(Player::Blue),
        std::cmp::Ordering::Less => Some(Player::Red),
    }
}

/// The moves of the latest turn: the last moves, all by the same player.
pub fn last_turn(moves: &[Move]) -> &[Move] {
    let Some(last) = moves.last() else { return &[] };
    let mut start = moves.len() - 1;
    while start > 0 && moves[start - 1].player == last.player {
        start -= 1;
    }
    &moves[start..]
}
