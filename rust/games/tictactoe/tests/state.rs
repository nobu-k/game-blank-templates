use std::collections::HashSet;

use tictactoe::describe::{line_name, square_name};
use tictactoe::drawing::{board_from, draw};
use tictactoe::model::{Board, EMPTY_BOARD, GameState, LINES, Level, Mark, Opponent, Score, Tally};
use tictactoe::{SOLUTION as RULES, game, saved, state};

const NO_TALLY: Tally = [Score { x: 0, o: 0, draws: 0 }; 4];

fn start(players: u8, level: Level) -> GameState {
    state::start_game(players, level, NO_TALLY)
}

fn play(mut current: GameState, squares: &[usize]) -> GameState {
    for &square in squares {
        current = state::place(&RULES, &current, square);
    }
    current
}

#[test]
fn x_and_o_take_turns_on_empty_squares_only() {
    let next = play(start(2, Level::Medium), &[4, 0]);
    assert_eq!(draw(&next.board), "O . .\n. X .\n. . .");
    assert_eq!(next.last_move, Some(0));
    assert_eq!(state::place(&RULES, &next, 4), next);
}

#[test]
fn a_win_counts_for_the_opponent_being_played_and_then_play_stops() {
    let won = play(start(2, Level::Medium), &[0, 3, 1, 4, 2]);
    assert_eq!(game::winner(&won.board), Some(Mark::X));
    assert_eq!(won.tally[Opponent::Friend as usize], Score { x: 1, o: 0, draws: 0 });
    assert_eq!(won.tally[Opponent::Medium as usize], Score::default());
    assert_eq!(state::place(&RULES, &won, 8), won);
}

#[test]
fn draws_and_losses_against_the_computer_count_by_level() {
    let drawn = play(start(1, Level::Hard), &[0, 4, 8, 1, 7, 6, 2, 5, 3]);
    assert!(game::is_full(&drawn.board));
    assert_eq!(drawn.tally[Opponent::Hard as usize], Score { x: 0, o: 0, draws: 1 });
    let lost = play(start(1, Level::Easy), &[0, 4, 1, 2, 8, 6]);
    assert_eq!(lost.tally[Opponent::Easy as usize], Score { x: 0, o: 1, draws: 0 });
}

#[test]
fn new_games_keep_the_tally() {
    let won = play(start(2, Level::Medium), &[0, 3, 1, 4, 2]);
    for next in [state::new_game(&won), state::choose_players(&won, 1), state::choose_level(&won, Level::Easy)] {
        assert_eq!(next.board, EMPTY_BOARD);
        assert_eq!(next.last_move, None);
        assert_eq!(next.tally, won.tally);
    }
    assert_eq!(state::choose_players(&won, 1).players, 1);
    assert_eq!(state::choose_level(&won, Level::Easy).level, Level::Easy);
}

#[test]
fn lit_lines_finds_every_line_with_three_in_a_row() {
    assert_eq!(state::lit_lines(&RULES, &board_from("X X X / O O . / . . .")), vec![[0, 1, 2]]);
    assert_eq!(state::lit_lines(&RULES, &board_from("X X X / O X O / O O X")), vec![[0, 1, 2], [0, 4, 8]]);
    assert!(state::lit_lines(&RULES, &EMPTY_BOARD).is_empty());
}

#[test]
fn easy_plays_any_free_square() {
    let board = board_from("X X . / O O . / . . .");
    assert_eq!(state::computer_move(&RULES, &board, Level::Easy, 0.0), Some(2));
    assert_eq!(state::computer_move(&RULES, &board, Level::Easy, 0.99), Some(8));
}

#[test]
fn medium_takes_a_win_before_it_blocks() {
    let board = board_from("X X . / O O . / X . .");
    assert_eq!(state::computer_move(&RULES, &board, Level::Medium, 0.0), Some(5));
}

#[test]
fn medium_blocks_but_easy_does_not() {
    let board = board_from("X X . / . O . / . . .");
    assert_eq!(state::computer_move(&RULES, &board, Level::Medium, 0.99), Some(2));
    assert_eq!(state::computer_move(&RULES, &board, Level::Easy, 0.99), Some(8));
}

#[test]
fn hard_answers_a_corner_with_the_center() {
    let board = board_from("X . . / . . . / . . .");
    assert_eq!(state::best_squares(&RULES, &board, Mark::O), vec![4]);
    assert_eq!(state::computer_move(&RULES, &board, Level::Hard, 0.5), Some(4));
}

#[test]
fn no_move_on_a_full_board() {
    let board = board_from("X O X / X O O / O X X");
    for level in [Level::Easy, Level::Medium, Level::Hard] {
        assert_eq!(state::computer_move(&RULES, &board, level, 0.5), None);
    }
}

#[test]
fn hard_never_loses_whatever_x_does() {
    fn explore(board: Board, seen: &mut HashSet<Board>, results: &mut HashSet<Option<Mark>>) {
        if !seen.insert(board) {
            return;
        }
        if state::is_over(&RULES, &board) {
            results.insert(game::winner(&board));
            return;
        }
        if game::next_mark(&board) == Mark::X {
            for square in game::empty_squares(&board) {
                explore(game::place_mark(board, square, Mark::X), seen, results);
            }
        } else {
            let choices = match game::winning_move(&board, Mark::O) {
                Some(win) => vec![win],
                None => state::best_squares(&RULES, &board, Mark::O),
            };
            for square in choices {
                explore(game::place_mark(board, square, Mark::O), seen, results);
            }
        }
    }
    let mut results = HashSet::new();
    explore(EMPTY_BOARD, &mut HashSet::new(), &mut results);
    assert_eq!(results, HashSet::from([Some(Mark::O), None]));
}

#[test]
fn names_of_squares_and_lines() {
    assert_eq!(square_name(0), "top left");
    assert_eq!(square_name(4), "center");
    let names: Vec<String> = LINES.into_iter().map(line_name).collect();
    assert_eq!(
        names,
        [
            "across the top row",
            "across the middle row",
            "across the bottom row",
            "down the left column",
            "down the middle column",
            "down the right column",
            "diagonally from the top left",
            "diagonally from the top right",
        ]
    );
}

#[test]
fn board_from_and_draw_read_each_other() {
    let drawing = "X O .\n. X .\n. . O";
    assert_eq!(draw(&board_from(drawing)), drawing);
}

#[test]
fn saved_starts_from_zero_keeps_what_makes_sense_and_reads_back() {
    kit::storage::use_memory();
    assert_eq!(saved::load_tally(), NO_TALLY);
    assert_eq!(saved::load_options(), (1, Level::Medium));

    kit::storage::set("tictactoe.tally.hard.o", 2);
    kit::storage::set("tictactoe.tally.easy.x", -1);
    kit::storage::set("tictactoe.players", 3);
    kit::storage::set("tictactoe.level", 7);
    let mut expected = NO_TALLY;
    expected[Opponent::Hard as usize].o = 2;
    assert_eq!(saved::load_tally(), expected);
    assert_eq!(saved::load_options(), (1, Level::Medium));

    expected[Opponent::Medium as usize] = Score { x: 3, o: 1, draws: 2 };
    saved::save_tally(&expected);
    saved::save_options(2, Level::Hard);
    assert_eq!(saved::load_tally(), expected);
    assert_eq!(saved::load_options(), (2, Level::Hard));
}
