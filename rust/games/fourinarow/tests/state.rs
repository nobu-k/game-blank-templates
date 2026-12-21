use std::collections::HashSet;
use std::time::Instant;

use fourinarow::describe::line_name;
use fourinarow::drawing::{board_from, draw};
use fourinarow::model::{Cell, Disc, EMPTY_BOARD, GameState, LastMove, Level, Opponent, Score, Tally};
use fourinarow::{SOLUTION as RULES, game, saved, state};

const NO_TALLY: Tally = [Score { red: 0, yellow: 0, draws: 0 }; 4];
/// Columns to press, from 1, that fill the board without four in a row.
const DRAWN: [usize; 7] = [1, 3, 2, 4, 5, 7, 6];

fn start(players: u8, level: Level) -> GameState {
    state::start_game(players, level, NO_TALLY)
}

fn play(mut current: GameState, cols: &[usize]) -> GameState {
    for &col in cols {
        current = state::drop(&RULES, &current, col);
    }
    current
}

fn drawn_game(level: Level) -> GameState {
    let cols: Vec<usize> = DRAWN.repeat(6).into_iter().map(|key| key - 1).collect();
    play(start(1, level), &cols)
}

#[test]
fn red_and_yellow_take_turns_and_discs_stack() {
    let next = play(start(2, Level::Medium), &[3, 3, 2]);
    assert_eq!(draw(&next.board).lines().rev().take(2).collect::<Vec<_>>(), [". . R R . . .", ". . . Y . . ."]);
    assert_eq!(next.last_move, Some(LastMove { col: 2, disc: Disc::Red }));
}

#[test]
fn a_full_column_takes_no_disc() {
    let full = play(start(2, Level::Medium), &[0; 6]);
    assert_eq!(game::lowest_empty_row(&full.board, 0), None);
    assert_eq!(state::drop(&RULES, &full, 0), full);
}

#[test]
fn a_win_counts_for_the_opponent_being_played_and_then_play_stops() {
    let won = play(start(2, Level::Medium), &[0, 0, 1, 1, 2, 2, 3]);
    assert_eq!(game::winner(&won.board).map(|won| won.disc), Some(Disc::Red));
    assert_eq!(won.tally[Opponent::Friend as usize], Score { red: 1, yellow: 0, draws: 0 });
    assert_eq!(won.tally[Opponent::Medium as usize], Score::default());
    assert_eq!(state::drop(&RULES, &won, 6), won);
}

#[test]
fn the_draw_in_the_try_it_text_is_a_draw() {
    let drawn = drawn_game(Level::Hard);
    assert!(game::is_full(&drawn.board));
    assert_eq!(game::winner(&drawn.board), None);
    assert_eq!(drawn.tally[Opponent::Hard as usize], Score { red: 0, yellow: 0, draws: 1 });
}

#[test]
fn new_games_keep_the_tally() {
    let won = play(start(2, Level::Medium), &[0, 0, 1, 1, 2, 2, 3]);
    for next in [state::new_game(&won), state::choose_players(&won, 1), state::choose_level(&won, Level::Easy)] {
        assert_eq!(next.board, EMPTY_BOARD);
        assert_eq!(next.last_move, None);
        assert_eq!(next.tally, won.tally);
    }
    assert_eq!(state::choose_players(&won, 1).players, 1);
    assert_eq!(state::choose_level(&won, Level::Easy).level, Level::Easy);
}

#[test]
fn lit_cells_finds_every_cell_in_four_in_a_row() {
    let five = board_from("R R R R R Y Y / Y Y Y R Y Y R");
    assert_eq!(state::lit_cells(&RULES, &five), (0..5).map(|col| Cell { col, row: 4 }).collect::<HashSet<_>>());
    assert!(state::lit_cells(&RULES, &EMPTY_BOARD).is_empty());
}

#[test]
fn easy_plays_any_column_with_room() {
    let board = board_from(". . . R . . .");
    assert_eq!(state::computer_move(&RULES, &board, Level::Easy, 0.0), Some(0));
    assert_eq!(state::computer_move(&RULES, &board, Level::Easy, 0.99), Some(6));
}

#[test]
fn medium_takes_a_win_before_it_blocks() {
    let board = board_from("Y Y Y . . . . / R R R . . . R");
    assert_eq!(state::computer_move(&RULES, &board, Level::Medium, 0.0), Some(3));
}

#[test]
fn medium_blocks_but_easy_does_not() {
    let board = board_from(". Y Y . . . . / R R R . . . .");
    assert_eq!(state::computer_move(&RULES, &board, Level::Medium, 0.99), Some(3));
    assert_eq!(state::computer_move(&RULES, &board, Level::Easy, 0.99), Some(6));
}

#[test]
fn hard_starts_in_the_middle() {
    assert_eq!(state::computer_move(&RULES, &board_from(". . . R . . ."), Level::Hard, 0.5), Some(3));
    assert_eq!(state::middle_most(&[0, 2, 4, 6]), [2, 4]);
    assert_eq!(state::middle_most(&[]), Vec::<usize>::new());
}

#[test]
fn hard_sees_a_trap_that_medium_misses() {
    // Red threatens to get three in a row with room at both ends.
    let board = board_from(". . Y . . . . / . . R R . . .");
    assert_eq!(state::best_columns(&RULES, &board, Disc::Yellow, state::HARD_DEPTH), (vec![1, 4], 0));
    assert_eq!(state::computer_move(&RULES, &board, Level::Hard, 0.0), Some(4));
    assert_eq!(state::computer_move(&RULES, &board, Level::Medium, 0.0), Some(0));
}

#[test]
fn hard_blocks_when_every_column_loses() {
    let board = board_from(". Y Y . . . . / . R R R . . .");
    assert_eq!(state::best_columns(&RULES, &board, Disc::Yellow, state::HARD_DEPTH), ((0..7).collect(), -1));
    assert_eq!(state::computer_move(&RULES, &board, Level::Hard, 0.99), Some(0));
}

#[test]
fn no_move_on_a_full_board() {
    let board = drawn_game(Level::Easy).board;
    for level in [Level::Easy, Level::Medium, Level::Hard] {
        assert_eq!(state::computer_move(&RULES, &board, level, 0.5), None);
    }
}

#[test]
fn hard_plays_quickly() {
    // The slowest boards are a few discs into a game, before lines start to win.
    let board = board_from(". . Y . . . . / . . R Y . . . / . Y R R . . . / R Y Y R R . .");
    let started = Instant::now();
    state::computer_move(&RULES, &board, Level::Hard, 0.5);
    let seconds = started.elapsed().as_secs_f64();
    println!("one move on Hard took {seconds:.3} s");
    assert!(seconds < 2.0);
}

#[test]
fn names_of_lines() {
    let cells = |list: [(i32, i32); 4]| list.map(|(col, row)| Cell { col, row });
    assert_eq!(line_name(&cells([(0, 5), (1, 5), (2, 5), (3, 5)])), "across the bottom row");
    assert_eq!(line_name(&cells([(0, 0), (1, 0), (2, 0), (3, 0)])), "across the top row");
    assert_eq!(line_name(&cells([(2, 0), (2, 1), (2, 2), (2, 3)])), "stacked in column 3");
    assert_eq!(line_name(&cells([(0, 5), (1, 4), (2, 3), (3, 2)])), "diagonally, up to the right");
    assert_eq!(line_name(&cells([(0, 2), (1, 3), (2, 4), (3, 5)])), "diagonally, down to the right");
    assert_eq!(line_name(&[]), "in a row");
}

#[test]
fn board_from_and_draw_read_each_other() {
    let drawing = [". . . . . . ."; 4].join("\n") + "\n. Y . . . . .\nR R . . . . .";
    assert_eq!(draw(&board_from(&drawing)), drawing);
    assert_eq!(board_from(". Y . . . . . / R R . . . . ."), board_from(&drawing));
    assert_eq!(board_from(""), EMPTY_BOARD);
}

#[test]
fn saved_starts_from_zero_keeps_what_makes_sense_and_reads_back() {
    kit::storage::use_memory();
    assert_eq!(saved::load_tally(), NO_TALLY);
    assert_eq!(saved::load_options(), (1, Level::Medium));

    kit::storage::set("fourinarow.tally.hard.yellow", 2);
    kit::storage::set("fourinarow.tally.easy.red", -1);
    kit::storage::set("fourinarow.players", 3);
    kit::storage::set("fourinarow.level", 7);
    let mut expected = NO_TALLY;
    expected[Opponent::Hard as usize].yellow = 2;
    assert_eq!(saved::load_tally(), expected);
    assert_eq!(saved::load_options(), (1, Level::Medium));

    expected[Opponent::Medium as usize] = Score { red: 3, yellow: 1, draws: 2 };
    saved::save_tally(&expected);
    saved::save_options(2, Level::Hard);
    assert_eq!(saved::load_tally(), expected);
    assert_eq!(saved::load_options(), (2, Level::Hard));
}
