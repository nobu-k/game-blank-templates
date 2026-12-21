//! The steps of Word Guess, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::model::{Entry, Streak};

fn some_words() -> Vec<Entry> {
    vec![
        Entry { word: "CAT", category: "Animals" },
        Entry { word: "APPLE", category: "Food" },
        Entry { word: "PARK", category: "Places" },
        Entry { word: "KITE", category: "Toys" },
    ]
}

fn words_context() -> String {
    some_words()
        .iter()
        .enumerate()
        .map(|(index, entry)| format!("{index}  {} ({})", entry.word, entry.category))
        .collect::<Vec<_>>()
        .join("\n")
}

fn masked_word(rules: Rules) -> Vec<Check> {
    [
        ("BANANA", vec![], "______"),
        ("BANANA", vec!['A'], "_A_A_A"),
        ("PUPPY", vec!['P', 'E', 'Y'], "P_PPY"),
        ("CAT", vec!['T', 'C', 'A'], "CAT"),
    ]
    .into_iter()
    .map(|(word, guessed, expected)| {
        check(format!("masked_word({word:?}, &{guessed:?})"), move || (rules.masked_word)(word, &guessed), format!("{expected:?}"))
    })
    .collect()
}

fn letter_for_key(rules: Rules) -> Vec<Check> {
    [("a", Some('A')), ("Q", Some('Q')), ("Enter", None), ("7", None)]
        .into_iter()
        .map(|(key, expected)| check(format!("letter_for_key({key:?})"), move || (rules.letter_for_key)(key), format!("{expected:?}")))
        .collect()
}

fn is_miss(rules: Rules) -> Vec<Check> {
    [("CAT", 'B', true), ("CAT", 'A', false), ("BANANA", 'N', false)]
        .into_iter()
        .map(|(word, letter, expected)| {
            check(format!("is_miss({word:?}, {letter:?})"), move || (rules.is_miss)(word, letter), expected.to_string())
        })
        .collect()
}

fn misses_left(rules: Rules) -> Vec<Check> {
    [
        ("CAT", vec![], 7, 7),
        ("CAT", vec!['A', 'B'], 7, 6),
        ("CAT", vec!['X', 'C', 'Y', 'Z'], 7, 4),
        ("BANANA", vec!['A', 'N', 'B'], 7, 7),
        ("CAT", vec!['B', 'D', 'E'], 3, 0),
    ]
    .into_iter()
    .map(|(word, guessed, chances, expected)| {
        check(
            format!("misses_left({word:?}, &{guessed:?}, {chances})"),
            move || (rules.misses_left)(word, &guessed, chances),
            expected.to_string(),
        )
    })
    .collect()
}

fn add_guess(rules: Rules) -> Vec<Check> {
    [
        (vec![], 'A', vec!['A']),
        (vec!['A', 'B'], 'C', vec!['A', 'B', 'C']),
        (vec!['A', 'B'], 'A', vec!['A', 'B']),
        (vec!['A', 'B'], 'B', vec!['A', 'B']),
    ]
    .into_iter()
    .map(|(guessed, letter, expected)| {
        let call = format!("add_guess(vec!{guessed:?}, {letter:?})");
        check(call, move || (rules.add_guess)(guessed.clone(), letter), format!("{expected:?}"))
    })
    .collect()
}

fn letter_state(rules: Rules) -> Vec<Check> {
    [('A', "Right"), ('B', "Wrong"), ('T', "Unused"), ('Z', "Unused")]
        .into_iter()
        .map(|(letter, expected)| {
            check(
                format!("letter_state(\"CAT\", &['A', 'B'], {letter:?})"),
                move || (rules.letter_state)("CAT", &['A', 'B'], letter),
                expected,
            )
        })
        .collect()
}

fn is_won(rules: Rules) -> Vec<Check> {
    [
        ("CAT", vec!['C', 'A', 'T'], true),
        ("CAT", vec!['T', 'X', 'A', 'C'], true),
        ("CAT", vec!['C', 'A'], false),
        ("BANANA", vec!['N', 'A', 'B'], true),
        ("CAT", vec![], false),
    ]
    .into_iter()
    .map(|(word, guessed, expected)| {
        check(format!("is_won({word:?}, &{guessed:?})"), move || (rules.is_won)(word, &guessed), expected.to_string())
    })
    .collect()
}

fn pick_word(rules: Rules) -> Vec<Check> {
    [(0.0, 0), (0.5, 2), (0.3, 1), (0.99, 3)]
        .into_iter()
        .map(|(random, expected)| {
            check(
                format!("pick_word(&words, {random:?})"),
                move || (rules.pick_word)(&some_words(), random),
                format!("{:?}", some_words()[expected]),
            )
            .with_context("words", words_context())
        })
        .collect()
}

fn streak_after(rules: Rules) -> Vec<Check> {
    let streak = |current, best| Streak { current, best };
    [
        (streak(2, 5), true, streak(3, 5)),
        (streak(5, 5), true, streak(6, 6)),
        (streak(3, 5), false, streak(0, 5)),
        (streak(0, 0), true, streak(1, 1)),
    ]
    .into_iter()
    .map(|(before, won, expected)| {
        check(format!("streak_after({before:?}, {won})"), move || (rules.streak_after)(before, won), format!("{expected:?}"))
    })
    .collect()
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "masked_word",
            file: "step01_masked_word.rs",
            goal: "Show the letters that were guessed, and a blank for every other letter of the word.",
            hint: "Start with let mut shown = String::new();. Then for letter in word.chars(), push the letter onto shown if guessed.contains(&letter), and BLANK if not. Give back shown after the loop.",
            try_it: "Click letters under the board: the ones in the word show up on its tiles, in every place they are. The line under the board says yes to every letter, even wrong ones. You’ll fix that in step 3.",
            checks: masked_word,
        },
        Step {
            name: "letter_for_key",
            file: "step02_letter_for_key.rs",
            goal: "Turn a key into a capital letter, or None if it isn’t a letter key.",
            hint: "If key.len() != 1, return None. Otherwise key.chars().next() gives Some(the one char); .to_ascii_uppercase() makes it a capital. If ALPHABET.contains(letter), give back Some(letter), and None if not.",
            try_it: "Type letters on your keyboard: they work like clicking the keys under the board.",
            checks: letter_for_key,
        },
        Step {
            name: "is_miss",
            file: "step03_is_miss.rs",
            goal: "Find out whether a letter is not in the word.",
            hint: "word.contains(letter) is true when the letter is in the word. You want the opposite: put ! in front of it.",
            try_it: "Guess a letter that isn’t in the word: the line under the board says so, and the letter is listed beside the balloons. No balloon pops yet.",
            checks: is_miss,
        },
        Step {
            name: "misses_left",
            file: "step04_misses_left.rs",
            goal: "Count the balloons left: one less for every wrong letter.",
            hint: "Start with let mut left = chances;. Loop with for &letter in guessed, and take 1 off left when is_miss(word, letter). Give back left after the loop.",
            try_it: "Guess wrong letters: a balloon pops for each one. Lose them all, and the game shows the word. Now press a wrong letter twice: two balloons pop! You’ll fix that next.",
            checks: misses_left,
        },
        Step {
            name: "add_guess",
            file: "step05_add_guess.rs",
            goal: "Add the letter to the guessed letters, unless it is there already.",
            hint: "guessed.contains(&letter) tells you whether it is there already. Only push it when it isn’t, and give back guessed either way.",
            try_it: "Press a letter you tried before: the line under the board says so, and no balloon pops.",
            checks: add_guess,
        },
        Step {
            name: "letter_state",
            file: "step06_letter_state.rs",
            goal: "Tell a key whether its letter is Unused, Right or Wrong.",
            hint: "First return LetterState::Unused if !guessed.contains(&letter). After that, the letter was guessed: LetterState::Wrong if is_miss(word, letter), and LetterState::Right if not.",
            try_it: "Guess some letters: their keys turn green or get crossed out, and you can’t press them again.",
            checks: letter_state,
        },
        Step {
            name: "is_won",
            file: "step07_is_won.rs",
            goal: "Find out whether every letter of the word has been guessed.",
            hint: "masked_word(word, guessed) has no BLANK in it once every letter is found. Strings have contains too, so !shown.contains(BLANK) checks that.",
            try_it: "Find every letter of the word: you win! Then press Next word, or Enter. It’s BANANA again, every time. You’ll fix that next.",
            checks: is_won,
        },
        Step {
            name: "pick_word",
            file: "step08_pick_word.rs",
            goal: "Pick a random word, with its clue, from the list.",
            hint: "words.len() as f64 turns the length into an f64, so you can multiply random by it, and as usize turns the result back into a whole number, dropping everything after the decimal point. Use it as the position: words[position].",
            try_it: "Press New word a few times: a different word every time, and the clue tells you what kind of thing it is.",
            checks: pick_word,
        },
        Step {
            name: "streak_after",
            file: "step09_streak_after.rs",
            goal: "Count the wins in a row, and keep the longest run as the best.",
            hint: "let current = if won { streak.current + 1 } else { 0 }; picks one of two values. Then give back Streak { current, best: ... }, with .max() for the best.",
            try_it: "Win a few words in a row: Streak goes up, and Best keeps your longest run, even after you close the game. Lose, or ask for a new word halfway, and Streak starts again from 0.",
            checks: streak_after,
        },
    ]
}
