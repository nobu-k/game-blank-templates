use wordguess::model::{ALPHABET, CHANCES, Entry, GameState, News, Status, Streak};
use wordguess::words::words;
use wordguess::{SOLUTION as RULES, game, saved, state};

fn entry(word: &'static str) -> Entry {
    Entry { word, category: "Test" }
}

fn start(word: &'static str, streak: Streak) -> GameState {
    state::start_game(entry(word), streak, 0, News::Start)
}

fn guessing(mut current: GameState, letters: &str) -> GameState {
    for letter in letters.chars() {
        current = state::guess(&RULES, &current, letter);
    }
    current
}

#[test]
fn the_words_are_capital_letters_with_a_clue() {
    let all = words();
    assert_eq!(all[0], Entry { word: "BANANA", category: "Food" });
    assert!(all.len() > 400);
    for entry in all {
        assert!(entry.word.len() >= 3, "{} is too short", entry.word);
        assert!(entry.word.chars().all(|letter| ALPHABET.contains(letter)), "{}", entry.word);
        assert!(!entry.category.is_empty());
    }
    let mut categories: Vec<&str> = all.iter().map(|entry| entry.category).collect();
    categories.dedup();
    assert_eq!(categories.len(), 14);
}

#[test]
fn new_entry_picks_from_the_whole_list() {
    assert_eq!(state::new_entry(&RULES, 0.0).word, "BANANA");
    assert_eq!(state::new_entry(&RULES, 0.999_999), *words().last().unwrap());
}

#[test]
fn guessing_finds_letters_and_counts_misses() {
    let next = guessing(start("BANANA", Streak::default()), "AX");
    assert_eq!(next.guessed, vec!['A', 'X']);
    assert_eq!(next.news, News::Wrong('X'));
    assert_eq!(game::misses_left("BANANA", &next.guessed, CHANCES), 6);
    let again = state::guess(&RULES, &next, 'A');
    assert_eq!(again.news, News::Again('A'));
    assert_eq!(again.guessed, next.guessed);
    assert_eq!(state::guess(&RULES, &next, 'N').news, News::Right('N'));
}

#[test]
fn finding_every_letter_wins_and_counts_the_streak() {
    let won = guessing(start("CAT", Streak { current: 2, best: 2 }), "CQAT");
    assert_eq!(won.status, Status::Won);
    assert_eq!(won.streak, Streak { current: 3, best: 3 });
    assert!(won.is_record);
    assert_eq!(state::guess(&RULES, &won, 'Z'), won, "nothing happens after the game");
    let not_a_record = guessing(start("CAT", Streak { current: 0, best: 4 }), "CAT");
    assert!(!not_a_record.is_record);
    assert_eq!(not_a_record.streak, Streak { current: 1, best: 4 });
}

#[test]
fn seven_wrong_letters_lose_and_end_the_streak() {
    let lost = guessing(start("CAT", Streak { current: 3, best: 5 }), "BDEFGHIJ");
    assert_eq!(lost.status, Status::Lost);
    assert_eq!(lost.guessed.len(), 7, "the eighth letter came after the end");
    assert_eq!(lost.streak, Streak { current: 0, best: 5 });
}

#[test]
fn keys_guess_only_letters() {
    let current = start("CAT", Streak::default());
    assert_eq!(state::press_key(&RULES, &current, "c").guessed, vec!['C']);
    assert_eq!(state::press_key(&RULES, &current, "Enter"), current);
    assert_eq!(state::press_key(&RULES, &current, "7"), current);
    assert_eq!(state::press_key(&RULES, &current, ""), current);
}

#[test]
fn a_new_word_halfway_ends_the_streak() {
    let halfway = guessing(start("CAT", Streak { current: 2, best: 2 }), "C");
    let next = state::new_game(&RULES, &halfway, 0.0);
    assert_eq!(next.entry.word, "BANANA");
    assert_eq!(next.streak, Streak { current: 0, best: 2 });
    assert_eq!(next.news, News::Skipped);
    assert_eq!(next.round, 1);
    assert!(next.guessed.is_empty());

    let untouched = state::new_game(&RULES, &start("CAT", Streak { current: 2, best: 2 }), 0.0);
    assert_eq!(untouched.streak, Streak { current: 2, best: 2 }, "no letter guessed yet");
    assert_eq!(untouched.news, News::Start);
    let after_a_win = state::new_game(&RULES, &guessing(start("CAT", Streak::default()), "CAT"), 0.0);
    assert_eq!(after_a_win.streak, Streak { current: 1, best: 1 });
    assert_eq!(after_a_win.news, News::Start);
}

#[test]
fn the_streak_is_read_back_safely() {
    assert_eq!(saved::read_streak(Some(3), Some(5)), Streak { current: 3, best: 5 });
    assert_eq!(saved::read_streak(None, None), Streak::default());
    assert_eq!(saved::read_streak(Some(-2), Some(4)), Streak { current: 0, best: 4 });
    assert_eq!(saved::read_streak(Some(6), Some(2)), Streak { current: 6, best: 6 });
    assert_eq!(saved::read_streak(Some(i64::MAX), None), Streak::default());
    kit::storage::use_memory();
    saved::save_streak(Streak { current: 2, best: 7 });
    assert_eq!(saved::load_streak(), Streak { current: 2, best: 7 });
}
