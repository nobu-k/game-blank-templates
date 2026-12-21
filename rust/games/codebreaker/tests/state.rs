use codebreaker::model::{Answer, CODE_LENGTH, COLORS, Code, GameState, MAX_GUESSES, Status, Turn};
use codebreaker::{SOLUTION as RULES, game, saved, state};
use kit::Random;

fn code() -> Code {
    vec![0, 4, 5, 2]
}

fn typed(mut current: GameState, colors: &[usize]) -> GameState {
    for &color in colors {
        current = state::add(&RULES, &current, color);
    }
    current
}

/// Types in a guess and checks it.
fn guessing(current: GameState, guess: &[usize]) -> GameState {
    state::check(&RULES, &typed(current, guess))
}

#[test]
fn new_code_makes_codes_of_four_pegs_in_the_six_colors() {
    let mut random = Random::seeded(1);
    let codes: Vec<Code> = (0..200).map(|_| state::new_code(&RULES, &mut || random.next_f64())).collect();
    assert!(codes.iter().all(|code| code.len() == CODE_LENGTH));
    let mut colors: Vec<usize> = codes.into_iter().flatten().collect();
    colors.sort();
    colors.dedup();
    assert_eq!(colors, (0..COLORS).collect::<Vec<_>>());
}

#[test]
fn adds_pegs_up_to_four_and_takes_the_last_one_back() {
    let start = state::start_game(code(), None, 0);
    let full = typed(start.clone(), &[1, 2, 3, 4, 5]);
    assert_eq!(full.guess, vec![1, 2, 3, 4]);
    assert_eq!(state::remove(&RULES, &full).guess, vec![1, 2, 3]);
    assert_eq!(state::remove(&RULES, &start).guess, Vec::<usize>::new());
}

#[test]
fn checks_only_a_full_guess() {
    let half = state::check(&RULES, &typed(state::start_game(code(), None, 0), &[1]));
    assert!(half.history.is_empty());
    assert_eq!(half.guess, vec![1]);
}

#[test]
fn answers_a_guess_and_starts_the_next_one() {
    let next = guessing(state::start_game(code(), None, 0), &[0, 2, 2, 1]);
    assert_eq!(next.history, vec![Turn { guess: vec![0, 2, 2, 1], answer: Answer { right_place: 1, wrong_place: 1 } }]);
    assert!(next.guess.is_empty());
    assert_eq!(next.status, Status::Playing);
}

#[test]
fn wins_with_the_code_and_records_the_fewest_guesses() {
    let won = guessing(guessing(state::start_game(code(), None, 0), &[3, 0, 5, 2]), &code());
    assert_eq!(won.status, Status::Won);
    assert_eq!(won.best, Some(2));
    assert!(won.is_record);

    let slower = guessing(state::start_game(code(), Some(1), 0), &code());
    assert_eq!((slower.best, slower.is_record), (Some(1), false));

    let faster = guessing(state::start_game(code(), Some(5), 0), &code());
    assert_eq!((faster.best, faster.is_record), (Some(1), true));
}

#[test]
fn loses_after_ten_wrong_guesses() {
    let mut current = state::start_game(code(), Some(3), 0);
    for _ in 0..MAX_GUESSES - 1 {
        current = guessing(current, &[1, 1, 1, 1]);
    }
    assert_eq!(current.status, Status::Playing);
    let lost = guessing(current, &[1, 1, 1, 1]);
    assert_eq!(lost.status, Status::Lost);
    assert_eq!(lost.history.len(), MAX_GUESSES);
    assert_eq!(lost.best, Some(3));
}

#[test]
fn ignores_the_pegs_and_the_board_once_the_game_is_over() {
    let gave_up = state::give_up(&typed(state::start_game(code(), None, 0), &[3]));
    assert_eq!(gave_up.status, Status::GaveUp);
    let after = guessing(state::remove(&RULES, &typed(gave_up.clone(), &[1])), &code());
    assert_eq!(after, gave_up);
    assert_eq!(state::give_up(&gave_up), gave_up);
}

#[test]
fn starts_a_new_game_with_a_new_round_and_the_same_best() {
    let won = guessing(state::start_game(code(), None, 0), &code());
    assert_eq!(state::new_game(&won, vec![1, 1, 2, 2]), state::start_game(vec![1, 1, 2, 2], Some(1), 1));
}

#[test]
fn the_possible_codes_always_include_the_code_and_guessing_the_first_wins_in_time() {
    let codes = game::all_codes(CODE_LENGTH, COLORS);
    let mut random = Random::seeded(7);
    for _ in 0..50 {
        let mut current = state::start_game(state::new_code(&RULES, &mut || random.next_f64()), None, 0);
        while current.status == Status::Playing {
            let possible = game::still_possible(&codes, &current.history);
            assert!(possible.contains(&current.code));
            let first = possible[0].clone();
            current = guessing(current, &first);
        }
        assert_eq!(current.status, Status::Won);
    }
}

#[test]
fn the_possible_codes_are_only_the_code_once_it_is_cracked() {
    let history = vec![Turn { guess: code(), answer: game::answer(&code(), &code()) }];
    assert_eq!(game::still_possible(&game::all_codes(CODE_LENGTH, COLORS), &history), vec![code()]);
}

#[test]
fn read_best_keeps_only_a_sensible_number_of_guesses() {
    assert_eq!(saved::read_best(Some(4)), Some(4));
    assert_eq!(saved::read_best(None), None);
    assert_eq!(saved::read_best(Some(0)), None);
    assert_eq!(saved::read_best(Some(-3)), None);
    assert_eq!(saved::read_best(Some(MAX_GUESSES as i64 + 1)), None);
}
