use std::collections::HashSet;

use dotsandboxes::describe::{box_count, dot_name, line_name};
use dotsandboxes::drawing::{draw, game_from};
use dotsandboxes::geometry::{Arrow, ends_of, line_after_key, on_board};
use dotsandboxes::model::{Box, Dir, Level, Line, Match, Move, Player, Point};
use dotsandboxes::{SOLUTION as RULES, game, saved, state};

fn across(col: i32, row: i32) -> Line {
    Line { dir: Dir::Across, col, row }
}

fn down(col: i32, row: i32) -> Line {
    Line { dir: Dir::Down, col, row }
}

fn two_players() -> Match {
    state::start_match(2, Level::Medium, 3)
}

fn play(mut current: Match, lines: &[Line]) -> Match {
    for &line in lines {
        current = state::draw(&RULES, &current, line);
    }
    current
}

#[test]
fn lines_are_drawn_and_the_turn_passes_when_no_box_is_taken() {
    let next = play(two_players(), &[across(0, 0), down(0, 0)]);
    assert_eq!(next.game.lines, vec![across(0, 0), down(0, 0)]);
    assert_eq!(next.game.turn, Player::Blue);
    assert_eq!(next.moves.iter().map(|each| each.player).collect::<Vec<_>>(), [Player::Blue, Player::Red]);
}

#[test]
fn lines_that_are_drawn_or_off_the_board_are_ignored() {
    let start = play(two_players(), &[across(0, 0)]);
    for line in [across(0, 0), across(3, 0), down(0, 3), down(-1, 0)] {
        assert_eq!(state::draw(&RULES, &start, line), start);
    }
}

#[test]
fn completed_boxes_go_to_the_player_who_then_draws_again() {
    let next = play(two_players(), &[across(0, 0), down(0, 0), across(0, 1), down(1, 0)]);
    assert_eq!(next.game.owners[0][0], Some(Player::Red));
    assert_eq!(next.game.turn, Player::Red);
    assert_eq!(next.moves.last(), Some(&Move { line: down(1, 0), player: Player::Red, taken: 1 }));
}

#[test]
fn play_stops_when_every_line_is_drawn() {
    let done = play(two_players(), &game::all_lines(3));
    assert!(game::is_over(&done.game));
    assert_eq!(done.moves.len(), 24);
    let scores = game::scores(&done.game.owners);
    assert_eq!(scores.blue + scores.red, 9);
    assert_eq!(state::draw(&RULES, &done, across(0, 0)), done);
}

#[test]
fn new_games_and_every_option_start_afresh() {
    let played = play(two_players(), &[across(0, 0)]);
    for next in [
        state::new_match(&played),
        state::choose_players(&played, 1),
        state::choose_level(&played, Level::Easy),
        state::choose_size(&played, 5),
    ] {
        assert!(next.game.lines.is_empty());
        assert!(next.moves.is_empty());
        assert_eq!(next.game.turn, Player::Blue);
    }
    let bigger = state::choose_size(&played, 5);
    assert_eq!(bigger.size, 5);
    assert_eq!(bigger.game, state::new_game(5));
    assert_eq!(state::choose_players(&played, 1).players, 1);
    assert_eq!(state::choose_level(&played, Level::Easy).level, Level::Easy);
}

fn offer() -> dotsandboxes::model::GameState {
    game_from("·───·   ·\n│   │\n·   ·   ·\n\n·   ·   ·", Player::Red)
}

#[test]
fn easy_draws_any_free_line() {
    let free: Vec<Line> = game::all_lines(2).into_iter().filter(|&line| !game::is_drawn(&offer().lines, line)).collect();
    assert_eq!(state::computer_line(&RULES, &offer(), Level::Easy, 0.0), free.first().copied());
    assert_eq!(state::computer_line(&RULES, &offer(), Level::Easy, 0.99), free.last().copied());
}

#[test]
fn medium_takes_a_box() {
    assert_eq!(state::computer_line(&RULES, &offer(), Level::Medium, 0.5), Some(across(0, 1)));
}

#[test]
fn no_line_once_every_line_is_drawn() {
    let mut full = state::new_game(3);
    full.lines = game::all_lines(3);
    assert_eq!(state::computer_line(&RULES, &full, Level::Easy, 0.5), None);
    assert_eq!(state::computer_line(&RULES, &full, Level::Medium, 0.5), None);
}

#[test]
fn whole_games_on_both_levels_and_medium_only_gives_boxes_away_when_it_must() {
    let mut random = kit::Random::seeded(7);
    for level in [Level::Easy, Level::Medium] {
        for _ in 0..20 {
            let mut current = state::start_match(1, level, 4);
            while !game::is_over(&current.game) {
                let game_now = &current.game;
                let line = state::computer_line(&RULES, game_now, level, random.next_f64()).expect("a line");
                if level == Level::Medium {
                    let takes = !game::completed_by(&game_now.lines, line, 4).is_empty();
                    let safe = game::safe_lines(&game_now.lines, 4);
                    assert!(takes || safe.is_empty() || safe.contains(&line));
                }
                current = state::draw(&RULES, &current, line);
            }
            let scores = game::scores(&current.game.owners);
            assert_eq!(scores.blue + scores.red, 16);
            assert_eq!(current.moves.len(), 40);
        }
    }
}

#[test]
fn count_taken_and_last_turn() {
    let before = state::new_game(2).owners;
    assert_eq!(state::count_taken(&before, &vec![vec![Some(Player::Blue), None], vec![None, Some(Player::Blue)]]), 2);
    assert_eq!(state::count_taken(&before, &before), 0);
    assert_eq!(state::count_taken(&before, &vec![vec![Some(Player::Red)]]), 1);
    let moves = [
        Move { line: across(0, 0), player: Player::Blue, taken: 0 },
        Move { line: across(1, 0), player: Player::Red, taken: 0 },
        Move { line: across(0, 1), player: Player::Red, taken: 1 },
    ];
    assert!(state::last_turn(&[]).is_empty());
    assert_eq!(state::last_turn(&moves), &moves[1..]);
}

#[test]
fn winner_or_a_draw() {
    let won = game_from("·───·───·\n│ B │ R │\n·───·───·\n│ B │ B │\n·───·───·", Player::Blue);
    assert_eq!(state::winner_of(&RULES, &won), Some(Player::Blue));
    let drawn = game_from("·───·───·\n│ B │ R │\n·───·───·\n│ R │ B │\n·───·───·", Player::Blue);
    assert_eq!(state::winner_of(&RULES, &drawn), None);
}

#[test]
fn lines_on_the_board() {
    assert!(game::all_lines(3).into_iter().all(|line| on_board(line, 3)));
    assert!(on_board(across(2, 3), 3));
    assert!(!on_board(across(3, 0), 3));
    assert!(on_board(down(3, 2), 3));
    assert!(!on_board(down(0, 3), 3));
}

#[test]
fn the_keyboard_cursor_moves_between_lines() {
    assert_eq!(line_after_key(across(0, 0), Arrow::Right, 3), across(1, 0));
    assert_eq!(line_after_key(across(2, 0), Arrow::Right, 3), across(2, 0));
    assert_eq!(line_after_key(across(0, 0), Arrow::Left, 3), across(0, 0));
    assert_eq!(line_after_key(across(1, 0), Arrow::Up, 3), across(1, 0));
    assert_eq!(line_after_key(across(1, 0), Arrow::Down, 3), down(1, 0));
    assert_eq!(line_after_key(down(1, 0), Arrow::Down, 3), across(1, 1));
    assert_eq!(line_after_key(down(1, 0), Arrow::Up, 3), across(1, 0));
    assert_eq!(line_after_key(down(3, 2), Arrow::Down, 3), across(2, 3));
    assert_eq!(line_after_key(across(2, 3), Arrow::Down, 3), across(2, 3));
    assert_eq!(line_after_key(down(3, 1), Arrow::Right, 3), down(3, 1));
}

#[test]
fn the_arrow_keys_reach_every_line() {
    let mut seen = HashSet::new();
    let mut todo = vec![across(0, 0)];
    while let Some(line) = todo.pop() {
        if seen.insert(line) {
            todo.extend([Arrow::Left, Arrow::Right, Arrow::Up, Arrow::Down].map(|arrow| line_after_key(line, arrow, 4)));
        }
    }
    assert_eq!(seen.len(), game::all_lines(4).len());
}

#[test]
fn names_of_dots_lines_and_counts() {
    assert_eq!(dot_name(Point { x: 0.0, y: 0.0 }), "A1");
    assert_eq!(line_name(across(1, 0)), "B1 to C1");
    assert_eq!(line_name(down(3, 2)), "D3 to D4");
    assert_eq!(ends_of(down(3, 2)), (Point { x: 3.0, y: 2.0 }, Point { x: 3.0, y: 3.0 }));
    assert_eq!(box_count(1), "1 box");
    assert_eq!(box_count(3), "3 boxes");
}

#[test]
fn game_from_reads_back_what_draw_draws() {
    let drawing = ["·───·───·───·", "│ B │       │", "·───·   ·───·", "        │ R", "·   ·   ·   ·", "", "·───·───·   ·"].join("\n");
    let game = game_from(&drawing, Player::Red);
    assert_eq!(game.size, 3);
    assert_eq!(game.owners[0][0], Some(Player::Blue));
    assert_eq!(game.owners[1][2], Some(Player::Red));
    assert_eq!(game.lines.len(), 11);
    assert_eq!(draw(&game, None, None), drawing);
    let marked = drawing.replace("│ B │       │", "│ B ║       │").replace("\n\n", "\n          ?\n");
    assert_eq!(draw(&game, Some(down(1, 0)), Some(Box { col: 2, row: 2 })), marked);
}

#[test]
fn saved_starts_with_one_player_on_medium_keeps_what_makes_sense_and_reads_back() {
    kit::storage::use_memory();
    assert_eq!(saved::load_options(), (1, Level::Medium, 4));
    kit::storage::set("dotsandboxes.players", 3);
    kit::storage::set("dotsandboxes.level", 7);
    kit::storage::set("dotsandboxes.size", 9);
    assert_eq!(saved::load_options(), (1, Level::Medium, 4));
    saved::save_options(2, Level::Easy, 5);
    assert_eq!(saved::load_options(), (2, Level::Easy, 5));
}
