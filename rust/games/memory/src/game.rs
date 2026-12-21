//! The logic of Memory as small functions, in the order in which the
//! exercises in learn/memory build them up. Each is the solution to one exercise.

use crate::model::{Card, Move, Status};

/// Whether the card at index may be turned over now.
pub fn can_flip(cards: &[Card], index: usize) -> bool {
    let face_up = cards.iter().filter(|card| card.status == Status::Up).count();
    cards[index].status == Status::Down && face_up < 2
}

/// Every picture from 0 up to pair_count twice: [0, 0, 1, 1, …].
pub fn make_pairs(pair_count: usize) -> Vec<usize> {
    let mut pictures = Vec::new();
    for picture in 0..pair_count {
        pictures.push(picture);
        pictures.push(picture);
    }
    pictures
}

/// Whether two cards are a pair: they have the same picture.
pub fn is_match(first: Card, second: Card) -> bool {
    first.picture == second.picture
}

/// The cards after a turn: the two face-up cards are found if they are a pair,
/// and face down again if not. It owns the cards, so it may change them and
/// give them back.
pub fn end_turn(mut cards: Vec<Card>) -> Vec<Card> {
    let face_up: Vec<Card> = cards.iter().filter(|card| card.status == Status::Up).copied().collect();
    let status = if is_match(face_up[0], face_up[1]) { Status::Found } else { Status::Down };
    for card in &mut cards {
        if card.status == Status::Up {
            card.status = status;
        }
    }
    cards
}

/// A new Vec with the same numbers in a random order: the Fisher-Yates shuffle.
/// random gives a number from 0 up to, but not including, 1 each time it's called.
pub fn shuffle(list: &[usize], random: &mut dyn FnMut() -> f64) -> Vec<usize> {
    let mut result = list.to_vec();
    for i in (1..result.len()).rev() {
        let j = (random() * (i + 1) as f64) as usize;
        result.swap(i, j);
    }
    result
}

/// How many pairs have been found. Cards that are up don't count yet.
pub fn pairs_found(cards: &[Card]) -> usize {
    cards.iter().filter(|card| card.status == Status::Found).count() / 2
}

/// The turns taken after turning over flips cards. Two make a turn.
pub fn turns_taken(flips: u32) -> u32 {
    flips / 2
}

/// Whether every card has been found.
pub fn is_won(cards: &[Card]) -> bool {
    cards.iter().all(|card| card.status == Status::Found)
}

/// The best score after a game won in turns: the fewest turns so far.
/// best is None before the first win.
pub fn best_after(best: Option<u32>, turns: u32) -> Option<u32> {
    match best {
        None => Some(turns),
        Some(best) => Some(best.min(turns)),
    }
}

/// The card one step in direction away from index, on a table size cards
/// wide. At the edge, index itself.
pub fn move_cursor(index: usize, direction: Move, size: usize) -> usize {
    let size = size as i32;
    let col = index as i32 % size + direction.col;
    let row = index as i32 / size + direction.row;
    if col < 0 || col >= size || row < 0 || row >= size {
        return index;
    }
    (row * size + col) as usize
}
