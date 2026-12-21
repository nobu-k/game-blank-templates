//! Sequences and playbacks as text, for tests and for the learner's checks.

use crate::model::Pad;

/// A list as it is written in Rust code after &, such as &[2, 0, 3].
pub fn slice(sequence: &[Pad]) -> String {
    format!("&{sequence:?}")
}

/// A Vec as it is written in Rust code, such as vec![2, 0] or vec![].
pub fn vec_of(sequence: &[Pad]) -> String {
    format!("vec!{sequence:?}")
}

/// When each pad of sequence is lit during a playback at speed, one mark per
/// quarter of a turn, under the seconds at which each turn starts.
pub fn timeline(sequence: &[Pad], speed: f64) -> String {
    let seconds: String = (0..=sequence.len()).map(|turn| format!("{:<4}", turn as f64 / speed)).collect();
    let marks: String = sequence.iter().map(|pad| format!("{pad}{pad}{pad}.")).collect();
    format!("seconds  {}\nlit pad  {marks}", seconds.trim_end())
}
