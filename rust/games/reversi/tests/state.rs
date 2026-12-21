use kit::Random;
use reversi::drawing::{board_from, draw};
use reversi::model::{Board, Cell, DiscCounts, GameState, Level, Move, Player};
use reversi::{SOLUTION as RULES, game, saved, state};

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

fn place_all(mut current: GameState, cells: &[(i32, i32)]) -> GameState {
    for &(col, row) in cells {
        current = state::place(&RULES, &current, cell(col, row));
    }
    current
}

fn row(board: &Board, row: usize) -> String {
    draw(board, &[]).lines().nth(row).unwrap().to_owned()
}

/// Plays a whole game between two computer levels, and returns the end and how many moves it took.
fn play_out(yellow: Level, purple: Level, random: &mut Random) -> (Board, usize) {
    let mut board = state::start_board();
    let mut turn = Some(Player::Yellow);
    let mut moves = 0;
    while let Some(player) = turn {
        let level = if player == Player::Yellow { yellow } else { purple };
        let cell = state::computer_move(&RULES, &board, player, level, random.next_f64()).unwrap_or_else(|| panic!("{player:?} found no move"));
        assert!(state::is_legal(&RULES, &board, cell, player));
        board = state::play(&RULES, &board, cell, player);
        turn = game::next_player(&board, player);
        moves += 1;
        assert!(moves <= 60);
    }
    (board, moves)
}

/// Yellow plays Cell { col: 0, row: 0 }, and then purple has no move left.
const BEFORE_PASS: &str = "
. P Y . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . P
. . . . . . . Y
";

#[test]
fn a_game_starts_with_two_discs_of_each_player_in_the_middle_and_yellow_to_move() {
    let start = state::start_game(2, Level::Medium);
    assert_eq!(row(&start.board, 3), ". . . P Y . . .");
    assert_eq!(row(&start.board, 4), ". . . Y P . . .");
    assert_eq!(game::count_discs(&start.board), DiscCounts { yellow: 2, purple: 2 });
    assert_eq!(start.turn, Some(Player::Yellow));
    assert_eq!(start.last_move, None);
}

#[test]
fn place_flips_what_it_traps_and_hands_over_the_turn() {
    let after = place_all(state::start_game(2, Level::Medium), &[(2, 3)]);
    assert_eq!(row(&after.board, 3), ". . Y Y Y . . .");
    assert_eq!(after.turn, Some(Player::Purple));
    assert_eq!(after.last_move, Some(Move { player: Player::Yellow, cell: cell(2, 3), flipped: vec![cell(3, 3)] }));
    assert_eq!(after.passed, None);
}

#[test]
fn place_refuses_squares_that_are_taken_or_flip_nothing() {
    let start = state::start_game(2, Level::Medium);
    for (col, row) in [(3, 3), (0, 0), (9, 9), (-1, 0)] {
        assert_eq!(state::place(&RULES, &start, cell(col, row)), start);
    }
}

#[test]
fn a_player_without_a_move_passes_and_the_game_ends_when_nobody_can_move() {
    let before = GameState { board: board_from(BEFORE_PASS), ..state::start_game(2, Level::Medium) };
    let passed = place_all(before, &[(0, 0)]);
    assert!(game::legal_moves(&passed.board, Player::Purple).is_empty());
    assert_eq!(passed.turn, Some(Player::Yellow));
    assert_eq!(passed.passed, Some(Player::Purple));

    let over = place_all(passed, &[(7, 5)]);
    assert_eq!(over.turn, None);
    assert_eq!(game::count_discs(&over.board), DiscCounts { yellow: 6, purple: 0 });
    assert_eq!(state::place(&RULES, &over, cell(4, 4)), over);
}

#[test]
fn new_games_and_new_options_start_over() {
    let played = place_all(state::start_game(2, Level::Medium), &[(2, 3)]);
    for after in [state::new_game(&played), state::choose_players(&played, 1), state::choose_level(&played, Level::Hard)] {
        assert_eq!(after.board, state::start_board());
        assert_eq!(after.turn, Some(Player::Yellow));
        assert_eq!(after.last_move, None);
    }
    assert_eq!(state::choose_players(&played, 1).players, 1);
    assert_eq!(state::choose_level(&played, Level::Hard).level, Level::Hard);
}

#[test]
fn easy_plays_any_legal_move() {
    let board = state::start_board();
    assert_eq!(state::computer_move(&RULES, &board, Player::Purple, Level::Easy, 0.0), Some(cell(4, 2)));
    assert_eq!(state::computer_move(&RULES, &board, Player::Purple, Level::Easy, 0.99), Some(cell(3, 5)));
}

#[test]
fn medium_flips_the_most_discs() {
    let board = board_from(
        "
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . Y P . . . . .
        . . . . . . . .
        . . . . . . . .
        . P P P Y . . .
        . . . . . . . .
        ",
    );
    assert_eq!(state::computer_move(&RULES, &board, Player::Yellow, Level::Medium, 0.0), Some(cell(0, 6)));
}

#[test]
fn hard_takes_a_corner_where_medium_flips_more() {
    let board = board_from(
        "
        . P Y . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . P P P Y .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        ",
    );
    assert_eq!(state::computer_move(&RULES, &board, Player::Yellow, Level::Medium, 0.0), Some(cell(2, 3)));
    assert_eq!(state::computer_move(&RULES, &board, Player::Yellow, Level::Hard, 0.0), Some(cell(0, 0)));
}

#[test]
fn hard_stays_off_the_squares_next_to_a_corner() {
    let board = board_from(
        "
        . . . . . . . .
        . . . . . . . .
        . . P . . . . .
        . . . Y . . . .
        . . . . P P . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        ",
    );
    assert_eq!(state::computer_move(&RULES, &board, Player::Yellow, Level::Medium, 0.0), Some(cell(1, 1)));
    assert_eq!(state::computer_move(&RULES, &board, Player::Yellow, Level::Hard, 0.0), Some(cell(5, 5)));
}

#[test]
fn no_move_when_there_is_none() {
    let board = board_from(
        "
        Y Y Y . . . . .
        Y P Y . . . . .
        Y Y Y . . . . .
        ",
    );
    for level in [Level::Easy, Level::Medium, Level::Hard] {
        assert_eq!(state::computer_move(&RULES, &board, Player::Yellow, level, 0.5), None);
    }
}

#[test]
fn whole_games_play_to_the_end_at_every_level() {
    let mut random = Random::seeded(7);
    for yellow in [Level::Easy, Level::Medium, Level::Hard] {
        for purple in [Level::Easy, Level::Medium, Level::Hard] {
            let (board, moves) = play_out(yellow, purple, &mut random);
            let counts = game::count_discs(&board);
            assert_eq!(counts.yellow + counts.purple, 4 + moves);
        }
    }
}

#[test]
fn hard_wins_most_games_against_easy_and_medium() {
    let mut random = Random::seeded(42);
    for purple in [Level::Easy, Level::Medium] {
        let wins = (0..20)
            .filter(|_| {
                let (board, _) = play_out(Level::Hard, purple, &mut random);
                let counts = game::count_discs(&board);
                counts.yellow > counts.purple
            })
            .count();
        assert!(wins >= 14, "Hard won only {wins} of 20 against {purple:?}");
    }
}

#[test]
fn position_score_adds_up_one_players_squares_and_takes_away_the_others() {
    let board = board_from(
        "
        Y P . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        P . . Y . . . .
        ",
    );
    let values = state::square_values(&RULES);
    assert_eq!(state::position_score(&values, &board, Player::Yellow), 10 + 1 - (-2 + 10));
    assert_eq!(state::position_score(&values, &board, Player::Purple), -3);
}

#[test]
fn flips_off_the_board_are_left_out() {
    let wild = reversi::Rules { flips_for: |_, _, _| vec![Cell { col: 3, row: 3 }, Cell { col: 9, row: 0 }, Cell { col: 0, row: -1 }], ..RULES };
    let after = state::place(&wild, &state::start_game(2, Level::Medium), cell(2, 3));
    assert_eq!(after.last_move.map(|last| last.flipped), Some(vec![cell(3, 3)]));
}

#[test]
fn the_computer_leaves_out_moves_off_the_board() {
    let wild = reversi::Rules { legal_moves: |_, _| vec![Cell { col: 8, row: 3 }, Cell { col: -1, row: 0 }], ..RULES };
    for level in [Level::Easy, Level::Hard] {
        assert_eq!(state::computer_move(&wild, &state::start_board(), Player::Yellow, level, 0.0), None);
    }
}

#[test]
fn is_on_board_knows_the_edges() {
    assert!(state::is_on_board(cell(0, 7)));
    assert!(!state::is_on_board(cell(8, 0)));
    assert!(!state::is_on_board(cell(0, -1)));
}

#[test]
fn board_from_and_draw_read_each_other_with_marks() {
    let board = board_from(BEFORE_PASS);
    assert_eq!(draw(&board, &[]), BEFORE_PASS.trim());
    assert_eq!(draw(&board, &[('*', &[cell(0, 0)])]).lines().next(), Some("* P Y . . . . ."));
}

#[test]
fn saved_options_start_with_one_player_on_medium_and_read_back_what_was_saved() {
    kit::storage::use_memory();
    assert_eq!(saved::load_options(), (1, Level::Medium));
    saved::save_options(2, Level::Hard);
    assert_eq!(saved::load_options(), (2, Level::Hard));
    kit::storage::set("reversi.level", 7);
    kit::storage::set("reversi.players", 5);
    assert_eq!(saved::load_options(), (1, Level::Medium));
}
