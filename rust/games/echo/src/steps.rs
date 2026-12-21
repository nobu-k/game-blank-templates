//! The steps of Echo, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{slice, timeline, vec_of};
use crate::model::{Key, Pad};

const PADS: &str = "pad 0: red circle\npad 1: blue triangle\npad 2: yellow diamond\npad 3: purple star";

const KEYS: &str = "pad 0: Key::Num1 or Key::ArrowUp\npad 1: Key::Num2 or Key::ArrowRight\npad 2: Key::Num3 or Key::ArrowLeft\npad 3: Key::Num4 or Key::ArrowDown";

const PLAYBACK: [Pad; 4] = [2, 0, 0, 3];

fn pad_for_key(rules: Rules) -> Vec<Check> {
    let keys = move |keys: [Key; 4], expected: &str| {
        let names: Vec<String> = keys.iter().map(|key| format!("Key::{key:?}")).collect();
        check(format!("pad_for_key(key) for the keys {}", names.join(", ")), move || keys.map(rules.pad_for_key), expected)
            .with_context("the keys of the pads", KEYS)
    };
    vec![
        keys([Key::Num1, Key::Num2, Key::Num3, Key::Num4], "[Some(0), Some(1), Some(2), Some(3)]"),
        keys([Key::ArrowUp, Key::ArrowRight, Key::ArrowLeft, Key::ArrowDown], "[Some(0), Some(1), Some(2), Some(3)]"),
        keys([Key::Num5, Key::Num0, Key::A, Key::Enter], "[None, None, None, None]"),
    ]
}

fn is_round_complete(rules: Rules) -> Vec<Check> {
    let cases: [(&[Pad], &[Pad], bool); 4] =
        [(&[2, 0, 3], &[2, 0], false), (&[2, 0, 3], &[2, 0, 3], true), (&[1], &[1], true), (&[1], &[], false)];
    cases
        .into_iter()
        .map(|(sequence, presses, expected)| {
            check(
                format!("is_round_complete({}, {})", slice(sequence), slice(presses)),
                move || (rules.is_round_complete)(sequence, presses),
                format!("{expected:?}"),
            )
        })
        .collect()
}

fn extend_sequence(rules: Rules) -> Vec<Check> {
    let extend = move |sequence: Vec<Pad>, random: f64, expected: Vec<Pad>| {
        check(format!("extend_sequence({}, {random:?})", vec_of(&sequence)), move || (rules.extend_sequence)(sequence.clone(), random), format!("{expected:?}"))
            .with_context("the pads", PADS)
    };
    vec![
        extend(vec![], 0.0, vec![0]),
        extend(vec![2, 0], 0.5, vec![2, 0, 2]),
        extend(vec![2, 0], 0.99, vec![2, 0, 3]),
        extend(vec![1, 1, 1], 0.3, vec![1, 1, 1, 1]),
    ]
}

fn is_correct_so_far(rules: Rules) -> Vec<Check> {
    let cases: [(&[Pad], bool, &str); 5] = [
        (&[], true, "nothing pressed yet"),
        (&[2, 0], true, "both right"),
        (&[2, 1], false, "the second press is wrong"),
        (&[1, 0], false, "the first press is wrong"),
        (&[2, 0, 3], true, "all right"),
    ];
    cases
        .into_iter()
        .map(|(presses, expected, where_)| {
            check(
                format!("is_correct_so_far(&[2, 0, 3], {}): {where_}", slice(presses)),
                move || (rules.is_correct_so_far)(&[2, 0, 3], presses),
                format!("{expected:?}"),
            )
        })
        .collect()
}

fn lit_pad_at(rules: Rules) -> Vec<Check> {
    let at = move |seconds: f64, speed: f64, expected: Option<Pad>, where_: &str| {
        let pads = if speed == 1.0 { "pad" } else { "pads" };
        check(
            format!("lit_pad_at({}, {seconds:?}, {speed:?}){where_}", slice(&PLAYBACK)),
            move || (rules.lit_pad_at)(&PLAYBACK, seconds, speed),
            format!("{expected:?}"),
        )
        .with_context(format!("the playback at {speed} {pads} a second (. means none)"), timeline(&PLAYBACK, speed))
    };
    vec![
        at(0.0, 1.0, Some(2), ", at the start"),
        at(1.5, 1.0, Some(0), ""),
        at(1.8, 1.0, None, ", between the two 0s"),
        at(4.2, 1.0, None, ", after the end"),
        at(1.6, 2.0, Some(3), ", twice as fast"),
    ]
}

fn speed_for(rules: Rules) -> Vec<Check> {
    [(1, 2.0), (2, 2.25), (5, 3.0), (9, 4.0), (20, 4.0)]
        .into_iter()
        .map(|(round, speed): (usize, f64)| check(format!("speed_for({round})"), move || (rules.speed_for)(round), format!("{speed:?}")))
        .collect()
}

fn best_after(rules: Rules) -> Vec<Check> {
    [(0, 4, 4), (7, 4, 7), (7, 9, 9), (5, 5, 5)]
        .into_iter()
        .map(|(best, score, expected): (u32, u32, u32)| {
            check(format!("best_after({best}, {score})"), move || (rules.best_after)(best, score), expected.to_string())
        })
        .collect()
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "pad_for_key",
            file: "step01_pad_for_key.rs",
            goal: "Make the keys 1 to 4 and the arrow keys press the pads.",
            hint: "A match has one arm for each pad, and | means “or” in a pattern: Key::Num1 | Key::ArrowUp => Some(0), is the arm for pad 0. The last arm, _ => None, catches every other key.",
            try_it: "Press the keys 1 to 4, or the arrow keys: each one lights up its pad. Then press Start, watch the pad and press it back. The round doesn't end yet: that comes next.",
            checks: pad_for_key,
        },
        Step {
            name: "is_round_complete",
            file: "step02_is_round_complete.rs",
            goal: "Find out whether as many pads were pressed as the sequence has.",
            hint: "sequence.len() is how many pads the game showed. Compare it with presses.len() using ==, and return what that gives.",
            try_it: "Press Start and press the pad back: the next round starts, one pad longer, and Score goes up. For now every pad is the red circle, and any pad you press counts.",
            checks: is_round_complete,
        },
        Step {
            name: "extend_sequence",
            file: "step03_extend_sequence.rs",
            goal: "Add one random pad to the end of the sequence.",
            hint: "Multiply random by 4.0, and turn that into a whole number with as usize, which drops the part after the decimal point. Push the number you get instead of the 0.",
            try_it: "Press New game: each round adds a random pad now. The game only lights up the newest one, so remember the ones before it! Any pad you press still counts.",
            checks: extend_sequence,
        },
        Step {
            name: "is_correct_so_far",
            file: "step04_is_correct_so_far.rs",
            goal: "Find out whether every press so far is the right pad.",
            hint: "for i in 0..presses.len() goes through every press. presses[i] != sequence[i] is true when press number i is wrong.",
            try_it: "Press a wrong pad: the game is over, and a ring marks the pad that was due. How far can you get while only the newest pad lights up?",
            checks: is_correct_so_far,
        },
        Step {
            name: "lit_pad_at",
            file: "step05_lit_pad_at.rs",
            goal: "Find which pad is lit at a moment of the playback.",
            hint: "Follow the numbered plan in the file, one line for each point. A place of sequence.len() or more is past the end, because the last pad is at sequence.len() - 1.",
            try_it: "Press New game: now the game plays the whole sequence, one pad after the other. The same pad twice in a row blinks twice.",
            checks: lit_pad_at,
        },
        Step {
            name: "speed_for",
            file: "step06_speed_for.rs",
            goal: "Make each round play a little faster, up to 4 pads a second.",
            hint: "Start from 2.0 and add 0.25 for each round after the first: (round as f64 - 1.0) * 0.25. a.min(b) gives the smaller of two numbers, so speed.min(4.0) is never more than 4.",
            try_it: "Play on to round 4 or 5: the pads light up a little faster each round.",
            checks: speed_for,
        },
        Step {
            name: "best_after",
            file: "step07_best_after.rs",
            goal: "Keep the higher score as the best.",
            hint: "a.max(b) gives the higher of two numbers. An if that compares the two works too.",
            try_it: "Finish a game: Best shows your score, and the game remembers it, even after you close it. Beat it to get a New best badge.",
            checks: best_after,
        },
    ]
}
