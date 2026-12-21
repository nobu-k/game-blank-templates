//! The logic of Echo as small functions, in the order in which the exercises
//! in learn/echo build them up. Each is the solution to one exercise.

use crate::model::{Key, LIT_PART, PAD_COUNT, Pad};

/// The pad a key presses: 1 to 4 or an arrow, and None for any other key.
pub fn pad_for_key(key: Key) -> Option<Pad> {
    match key {
        Key::Num1 | Key::ArrowUp => Some(0),
        Key::Num2 | Key::ArrowRight => Some(1),
        Key::Num3 | Key::ArrowLeft => Some(2),
        Key::Num4 | Key::ArrowDown => Some(3),
        _ => None,
    }
}

/// Whether as many pads were pressed as the sequence has.
pub fn is_round_complete(sequence: &[Pad], presses: &[Pad]) -> bool {
    presses.len() == sequence.len()
}

/// The sequence with one random pad added at the end. It owns the sequence,
/// so it may change it. random is from 0 up to, but not including, 1.
pub fn extend_sequence(mut sequence: Vec<Pad>, random: f64) -> Vec<Pad> {
    sequence.push((random * PAD_COUNT as f64) as Pad);
    sequence
}

/// Whether every press so far is the pad at the same place in the sequence.
pub fn is_correct_so_far(sequence: &[Pad], presses: &[Pad]) -> bool {
    for (i, press) in presses.iter().enumerate() {
        if sequence.get(i) != Some(press) {
            return false;
        }
    }
    true
}

/// The pad lit seconds after the playback began, at speed pads a second, or
/// None when none is: between two pads, and after the last.
pub fn lit_pad_at(sequence: &[Pad], seconds: f64, speed: f64) -> Option<Pad> {
    let turns = seconds * speed;
    let place = turns.floor() as usize;
    if place >= sequence.len() {
        return None;
    }
    if turns - place as f64 >= LIT_PART {
        return None;
    }
    Some(sequence[place])
}

/// How many pads a second the playback shows in round round.
pub fn speed_for(round: usize) -> f64 {
    (2.0 + (round as f64 - 1.0) * 0.25).min(4.0)
}

/// The best score after a game that scored score: the higher one.
pub fn best_after(best: u32, score: u32) -> u32 {
    best.max(score)
}
