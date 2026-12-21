//! The logic of Word Guess as small functions, in the order in which the
//! exercises in learn/wordguess build them up. Each is the solution to one exercise.

use crate::model::{ALPHABET, BLANK, Entry, LetterState, Streak};

/// The word as the player sees it: the letters found so far, and BLANK for every other one.
pub fn masked_word(word: &str, guessed: &[char]) -> String {
    let mut shown = String::new();
    for letter in word.chars() {
        shown.push(if guessed.contains(&letter) { letter } else { BLANK });
    }
    shown
}

/// The capital letter a key on the keyboard stands for, or None for any other key.
pub fn letter_for_key(key: &str) -> Option<char> {
    let letter = key.chars().next()?.to_ascii_uppercase();
    if key.len() == 1 && ALPHABET.contains(letter) { Some(letter) } else { None }
}

/// Whether the letter is not in the word.
pub fn is_miss(word: &str, letter: char) -> bool {
    !word.contains(letter)
}

/// The chances left: one less for every guessed letter that isn't in the word.
pub fn misses_left(word: &str, guessed: &[char], chances: i32) -> i32 {
    let mut left = chances;
    for &letter in guessed {
        if is_miss(word, letter) {
            left -= 1;
        }
    }
    left
}

/// The guessed letters with letter at the end, unless it was guessed already.
/// It owns guessed, so it may change it and give it back.
pub fn add_guess(guessed: Vec<char>, letter: char) -> Vec<char> {
    let mut guessed = guessed;
    if !guessed.contains(&letter) {
        guessed.push(letter);
    }
    guessed
}

/// How the key for letter looks: not tried yet, right or wrong.
pub fn letter_state(word: &str, guessed: &[char], letter: char) -> LetterState {
    if !guessed.contains(&letter) {
        return LetterState::Unused;
    }
    if is_miss(word, letter) { LetterState::Wrong } else { LetterState::Right }
}

/// Whether every letter of the word has been found.
pub fn is_won(word: &str, guessed: &[char]) -> bool {
    !masked_word(word, guessed).contains(BLANK)
}

/// A random word, with its clue, from the list.
/// random is from 0 up to, but not including, 1.
pub fn pick_word(words: &[Entry], random: f64) -> Entry {
    words[(random * words.len() as f64) as usize]
}

/// The streak after a game: one longer after a win, back to 0 after a loss.
/// The best is the longest one yet.
pub fn streak_after(streak: Streak, won: bool) -> Streak {
    let current = if won { streak.current + 1 } else { 0 };
    Streak { current, best: streak.best.max(current) }
}
