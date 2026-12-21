use checkers::drawing::{board_from, draw};
use checkers::model::{Board, Cell, DRAW_TURNS, GameState, Level, Move, Piece, PieceCounts, Player};
use checkers::{Rules, SOLUTION as RULES, game, saved, state};
use kit::Random;

fn at(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

fn with_board(board: Board, turn: Player, players: u8, level: Level) -> GameState {
    GameState { board, turn, ..state::start_game(&RULES, players, level) }
}

fn two_players(board: Board) -> GameState {
    with_board(board, Player::Yellow, 2, Level::Easy)
}

/// Picks the piece on from and then the square to, like two clicks.
fn move_piece(current: &GameState, from: Cell, to: Cell) -> GameState {
    let picked = state::pick(&RULES, current, from);
    state::pick(&RULES, &picked, to)
}

fn rows(board: &Board) -> Vec<String> {
    draw(board, &[]).lines().map(str::to_owned).collect()
}

/// Plays a whole game between two computer levels, and returns the end.
fn play_out(yellow: Level, blue: Level, random: &mut Random) -> GameState {
    let mut current = state::start_game(&RULES, 2, Level::Easy);
    let mut moves = 0;
    while !state::is_over(&RULES, &current) {
        moves += 1;
        assert!(moves <= 1000, "the game never ends");
        let level = if current.turn == Player::Yellow { yellow } else { blue };
        let found = state::computer_move(&RULES, &GameState { level, ..current }, random.next_f64()).unwrap_or_else(|| panic!("{:?} found no move", current.turn));
        assert!(state::current_moves(&RULES, &current).contains(&found));
        current = state::drop(&RULES, &current, found.from, found.to);
    }
    current
}

/// Yellow can jump twice in a row from Cell { col: 2, row: 7 }.
const DOUBLE_JUMP: &str = "
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. b . . . . . .
. . . . . . . .
. b . . . . . b
. . y . . . y .
";

#[test]
fn a_game_starts_with_twelve_pieces_each_and_yellow_to_move() {
    let start = state::start_game(&RULES, 2, Level::Easy);
    assert_eq!(
        draw(&start.board, &[]),
        [
            ". b . b . b . b",
            "b . b . b . b .",
            ". b . b . b . b",
            ". . . . . . . .",
            ". . . . . . . .",
            "y . y . y . y .",
            ". y . y . y . y",
            "y . y . y . y .",
        ]
        .join("\n")
    );
    assert_eq!(game::count_pieces(&start.board), PieceCounts { yellow: 12, blue: 12 });
    assert_eq!(start.turn, Player::Yellow);
    assert_eq!(state::current_moves(&RULES, &start).len(), 7);
}

#[test]
fn a_click_picks_up_a_piece_of_the_player_to_move_and_another_moves_it() {
    let start = state::start_game(&RULES, 2, Level::Easy);
    let picked = state::pick(&RULES, &start, at(2, 5));
    assert_eq!(picked.picked, Some(at(2, 5)));
    assert_eq!(state::pick(&RULES, &start, at(1, 2)), start);

    let moved = state::pick(&RULES, &picked, at(3, 4));
    assert_eq!(rows(&moved.board)[4..6], [". . . y . . . .", "y . . . y . y ."]);
    assert_eq!(moved.turn, Player::Blue);
    assert_eq!(moved.picked, None);
    let last = moved.last_move.unwrap();
    assert_eq!((last.player, last.mv, last.taken, last.crowned, last.count), (Player::Yellow, Move { from: at(2, 5), to: at(3, 4), captured: None }, None, false, 1));
}

#[test]
fn a_piece_is_put_down_where_it_cant_go_and_another_can_be_picked() {
    let picked = state::pick(&RULES, &state::start_game(&RULES, 2, Level::Easy), at(2, 5));
    assert_eq!(state::pick(&RULES, &picked, at(4, 5)).picked, Some(at(4, 5)));
    assert_eq!(state::pick(&RULES, &picked, at(2, 3)).picked, None);
    assert_eq!(state::let_go(&picked).picked, None);
}

#[test]
fn a_jump_takes_a_piece_and_the_same_piece_jumps_on_while_it_can() {
    let start = two_players(board_from(DOUBLE_JUMP));
    // Jumping is a must: the piece that can't jump has no move.
    assert_eq!(state::current_moves(&RULES, &start), [Move { from: at(2, 7), to: at(0, 5), captured: Some(at(1, 6)) }]);

    let first = move_piece(&start, at(2, 7), at(0, 5));
    assert_eq!(rows(&first.board)[4..], [". b . . . . . .", "y . . . . . . .", ". . . . . . . b", ". . . . . . y ."]);
    assert_eq!(first.turn, Player::Yellow);
    assert_eq!(first.chain, Some(at(0, 5)));
    assert_eq!(first.picked, Some(at(0, 5)));
    assert_eq!(first.last_move.unwrap().taken, Some(Piece { player: Player::Blue, is_king: false }));

    // In the middle of a jump, no other piece may move.
    assert_eq!(state::pick(&RULES, &first, at(6, 7)), first);
    assert_eq!(state::let_go(&first), first);

    let second = state::pick(&RULES, &first, at(2, 3));
    assert_eq!(second.turn, Player::Blue);
    assert_eq!(second.chain, None);
    assert_eq!(game::count_pieces(&second.board), PieceCounts { yellow: 2, blue: 1 });
}

#[test]
fn a_piece_on_the_far_row_is_crowned_and_its_turn_ends() {
    // As a king, it could jump on over Cell { col: 2, row: 1 }, but not now.
    let board = board_from(
        "
        . . . . . . . .
        . . b . b . . .
        . . . . . y . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        b . . . . . . .
        ",
    );
    let crowned = move_piece(&two_players(board), at(5, 2), at(3, 0));
    assert_eq!(rows(&crowned.board)[0], ". . . Y . . . .");
    assert!(crowned.last_move.unwrap().crowned);
    assert_eq!(crowned.turn, Player::Blue);
    assert_eq!(crowned.chain, None);
}

#[test]
fn a_dragged_piece_moves_where_it_may_and_stays_picked_where_it_may_not() {
    let start = state::start_game(&RULES, 2, Level::Easy);
    assert_eq!(state::drop(&RULES, &start, at(0, 5), at(1, 4)).turn, Player::Blue);
    let missed = state::drop(&RULES, &start, at(0, 5), at(0, 4));
    assert_eq!(missed.board, start.board);
    assert_eq!(missed.picked, Some(at(0, 5)));
}

#[test]
fn only_the_computer_moves_blue_with_one_player() {
    let start = state::start_game(&RULES, 1, Level::Easy);
    let blue_turn = move_piece(&start, at(2, 5), at(3, 4));
    assert_eq!(state::pick(&RULES, &blue_turn, at(1, 2)), blue_turn);
    let reply = Move { from: at(1, 2), to: at(0, 3), captured: None };
    let after = state::computer(&RULES, &blue_turn, reply);
    assert_eq!(after.turn, Player::Yellow);
    assert_eq!(state::computer(&RULES, &after, reply), after);
    let nonsense = Move { from: at(1, 2), to: at(5, 5), captured: None };
    assert_eq!(state::computer(&RULES, &blue_turn, nonsense), blue_turn);
}

#[test]
fn the_game_ends_when_the_player_to_move_has_no_piece_or_no_move() {
    let board = board_from(
        "
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . b . . .
        . . . y . . . .
        ",
    );
    let over = move_piece(&two_players(board), at(3, 4), at(5, 2));
    assert!(!state::has_pieces(&over.board, Player::Blue));
    assert_eq!(state::winner_of(&RULES, &over), Some(Player::Yellow));
    assert!(state::is_over(&RULES, &over));
    assert!(state::current_moves(&RULES, &over).is_empty());
    assert_eq!(state::pick(&RULES, &over, at(5, 2)), over);

    let stuck = board_from(
        "
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . b . . .
        . . . . . b . b
        . . . . . . y .
        ",
    );
    assert_eq!(game::winner(&stuck, Player::Yellow), Some(Player::Blue));
    assert_eq!(state::winner_of(&RULES, &two_players(stuck)), Some(Player::Blue));
}

#[test]
fn many_turns_with_only_kings_moving_and_no_capture_are_a_draw() {
    let board = board_from(
        "
        . . . . . . . B
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        Y . . . . . . .
        ",
    );
    let mut current = two_players(board);
    let yellow = [at(0, 7), at(1, 6)];
    let blue = [at(7, 0), at(6, 1)];
    for turn in 0..DRAW_TURNS {
        assert!(!state::is_draw(&current));
        let (a, b) = if turn % 4 < 2 { (0, 1) } else { (1, 0) };
        let pieces = if current.turn == Player::Yellow { yellow } else { blue };
        current = move_piece(&current, pieces[a], pieces[b]);
    }
    assert_eq!(current.quiet_turns, DRAW_TURNS);
    assert!(state::is_draw(&current));
    assert_eq!(state::winner_of(&RULES, &current), None);
    assert!(state::is_over(&RULES, &current));
}

#[test]
fn a_new_game_or_new_options_start_over() {
    let played = move_piece(&state::start_game(&RULES, 2, Level::Easy), at(2, 5), at(3, 4));
    for after in [state::new_game(&RULES, &played), state::choose_players(&RULES, &played, 1), state::choose_level(&RULES, &played, Level::Medium)] {
        assert_eq!(after.board, game::start_board());
        assert_eq!(after.turn, Player::Yellow);
        assert_eq!(after.last_move, None);
    }
    assert_eq!(state::choose_players(&RULES, &played, 1).players, 1);
    assert_eq!(state::choose_level(&RULES, &played, Level::Medium).level, Level::Medium);
}

fn computer(board: Board, level: Level) -> GameState {
    with_board(board, Player::Blue, 1, level)
}

#[test]
fn easy_plays_any_legal_move() {
    let board = game::start_board();
    let moves = game::legal_moves(&board, Player::Blue);
    assert_eq!(state::computer_move(&RULES, &computer(board, Level::Easy), 0.0), Some(moves[0]));
    assert_eq!(state::computer_move(&RULES, &computer(board, Level::Easy), 0.99), Some(moves[6]));
}

#[test]
fn medium_keeps_its_pieces_out_of_reach() {
    // Moving to Cell { col: 2, row: 3 } would let yellow jump it.
    let board = board_from(
        "
        . . . . . . . .
        . . . . . . . .
        . b . . . . . .
        . . . . . . . .
        . . . y . . . .
        ",
    );
    assert_eq!(state::computer_move(&RULES, &computer(board, Level::Medium), 0.99), Some(Move { from: at(1, 2), to: at(0, 3), captured: None }));
    assert_eq!(state::computer_move(&RULES, &computer(board, Level::Easy), 0.99), Some(Move { from: at(1, 2), to: at(2, 3), captured: None }));
}

#[test]
fn in_the_middle_of_a_jump_it_jumps_on_and_on_medium_on_to_more_jumps() {
    let board = board_from(
        "
        . . . . . . . .
        . . . . . . . .
        . . . b . . . .
        . . y . y . . .
        . . . . . . . .
        . . . . . . y .
        ",
    );
    let current = GameState { chain: Some(at(3, 2)), ..computer(board, Level::Medium) };
    for random in [0.0, 0.99] {
        assert_eq!(state::computer_move(&RULES, &current, random).map(|mv| mv.to), Some(at(5, 4)));
    }
}

#[test]
fn no_move_is_found_when_there_is_none() {
    let board = board_from(
        "
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . y
        . . . . y . y .
        ",
    );
    for level in [Level::Easy, Level::Medium] {
        assert_eq!(state::computer_move(&RULES, &computer(board, level), 0.5), None);
    }
}

#[test]
fn whole_games_end_and_medium_beats_easy_most_of_the_time() {
    let mut random = Random::seeded(7);
    let medium_wins = (0..20).filter(|_| state::winner_of(&RULES, &play_out(Level::Medium, Level::Easy, &mut random)) == Some(Player::Yellow)).count();
    assert!(medium_wins >= 15, "Medium won only {medium_wins} of 20");
    assert!(state::is_over(&RULES, &play_out(Level::Easy, Level::Easy, &mut random)));
}

#[test]
fn moves_off_the_board_from_a_learner_are_left_out() {
    let wild: fn(&Board, Player) -> Vec<Move> = |_, _| vec![Move { from: at(0, 5), to: at(-1, 4), captured: None }];
    let rules = Rules { legal_moves: wild, ..RULES };
    let start = state::start_game(&rules, 2, Level::Easy);
    assert!(state::current_moves(&rules, &start).is_empty());
    assert_eq!(state::computer_move(&rules, &computer(start.board, Level::Easy), 0.0), None);
    // Clicking around does nothing, and doesn't panic.
    assert_eq!(move_piece(&start, at(0, 5), at(1, 4)).last_move.map(|last| last.mv.to), Some(at(1, 4)));
    let picked = state::pick(&rules, &start, at(0, 5));
    assert_eq!(state::pick(&rules, &picked, at(1, 4)).last_move, None);
}

#[test]
fn board_from_and_draw_read_each_other_with_marks() {
    let drawing = ". y B .\n. . . .";
    let board = board_from(drawing);
    assert_eq!(rows(&board)[0], ". y B . . . . .");
    assert_eq!(draw(&board, &[('*', &[at(0, 0)])]).lines().next(), Some("* y B . . . . ."));
}

#[test]
fn saved_options_start_with_one_player_on_easy_and_read_back() {
    kit::storage::use_memory();
    assert_eq!(saved::load_options(), (1, Level::Easy));
    kit::storage::set("checkers.level", 9);
    assert_eq!(saved::load_options(), (1, Level::Easy));
    saved::save_options(2, Level::Medium);
    assert_eq!(saved::load_options(), (2, Level::Medium));
}
