use snake::model::{COLS, Cell, Direction, Ending, GameState, ROWS, START_SNAKE, Status};
use snake::{SOLUTION as RULES, game, state};

/// Enough seconds for one move at any speed.
const LONG: f64 = 1.0;

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

fn playing() -> GameState {
    GameState { status: Status::Playing, ..state::start_game(&RULES, 0, 0.0, 0) }
}

/// Advances move by move, count times.
fn moves(mut current: GameState, count: usize) -> GameState {
    for _ in 0..count {
        current = state::advance(&RULES, &current, LONG, 0.0);
    }
    current
}

fn is_on_snake(state: &GameState, at: Cell) -> bool {
    state.snake.iter().any(|&part| game::same_cell(part, at))
}

#[test]
fn start_game_waits_for_the_first_key_with_the_food_off_the_snake() {
    for random in [0.0, 0.25, 0.5, 0.999] {
        let start = state::start_game(&RULES, 7, random, 0);
        assert_eq!(start.status, Status::Ready);
        assert_eq!(start.best, 7);
        assert_eq!(start.snake, START_SNAKE.to_vec());
        assert!(!is_on_snake(&start, start.food.unwrap()));
    }
}

#[test]
fn advance_moves_only_once_enough_time_has_passed() {
    let start = GameState { food: Some(cell(0, 0)), ..playing() };
    let waiting = state::advance(&RULES, &start, 0.1, 0.0);
    assert_eq!(waiting.snake, start.snake);
    let moved = state::advance(&RULES, &waiting, 0.1, 0.0);
    assert_eq!(moved.snake[0], cell(6, 7));
    assert!(moved.wait.abs() < 1e-9);
}

#[test]
fn advance_moves_at_most_one_cell_at_a_time() {
    let moved = state::advance(&RULES, &GameState { food: Some(cell(0, 0)), ..playing() }, 10.0, 0.0);
    assert_eq!(moved.snake[0], cell(6, 7));
}

#[test]
fn advance_does_nothing_unless_the_game_is_being_played() {
    for status in [Status::Ready, Status::Paused, Status::Over] {
        let still = GameState { status, ..playing() };
        assert_eq!(state::advance(&RULES, &still, LONG, 0.0), still);
    }
}

#[test]
fn eating_grows_scores_and_puts_new_food_off_the_snake() {
    let fed = state::advance(&RULES, &GameState { food: Some(cell(6, 7)), ..playing() }, LONG, 0.0);
    assert_eq!(fed.snake.len(), 4);
    assert_eq!(fed.score, 1);
    assert_eq!(fed.food, Some(cell(0, 0)));
    assert!(!is_on_snake(&fed, fed.food.unwrap()));
}

#[test]
fn the_game_ends_at_the_wall_with_the_snake_where_it_was() {
    let before = moves(GameState { food: Some(cell(0, 0)), ..playing() }, (COLS - 6) as usize);
    assert_eq!(before.snake[0], cell(COLS - 1, 7));
    let after = state::advance(&RULES, &before, LONG, 0.0);
    assert_eq!(after.status, Status::Over);
    assert_eq!(after.ending, Some(Ending::Wall));
    assert_eq!(after.snake, before.snake);
}

#[test]
fn the_game_ends_when_the_snake_runs_into_itself() {
    let curled = GameState {
        snake: vec![cell(5, 5), cell(4, 5), cell(4, 6), cell(5, 6), cell(6, 6), cell(7, 6)],
        direction: Direction::Right,
        turns: vec![Direction::Down],
        food: Some(cell(0, 0)),
        ..playing()
    };
    let over = state::advance(&RULES, &curled, LONG, 0.0);
    assert_eq!(over.status, Status::Over);
    assert_eq!(over.ending, Some(Ending::Itself));
}

#[test]
fn the_best_score_is_kept_and_a_new_one_marked() {
    // A snake about to leave the board at the top
    let crash = |score| {
        let start = GameState { score, best: 5, snake: vec![cell(0, 0)], direction: Direction::Up, ..playing() };
        state::advance(&RULES, &start, LONG, 0.0)
    };
    assert_eq!((crash(3).best, crash(3).is_record), (5, false));
    assert_eq!((crash(8).best, crash(8).is_record), (8, true));
}

#[test]
fn filling_the_board_wins() {
    let path: Vec<Cell> =
        (0..ROWS).flat_map(|row| (0..COLS).map(move |i| cell(if row % 2 == 1 { COLS - 1 - i } else { i }, row))).collect();
    let food = *path.last().unwrap();
    let mut snake = path[..path.len() - 1].to_vec();
    snake.reverse();
    let won = state::advance(&RULES, &GameState { snake, food: Some(food), direction: Direction::Right, ..playing() }, LONG, 0.0);
    assert_eq!(won.snake.len(), (COLS * ROWS) as usize);
    assert_eq!(won.food, None);
    assert_eq!(won.status, Status::Over);
    assert_eq!(won.ending, Some(Ending::Full));
}

#[test]
fn steer_starts_a_waiting_game_and_resumes_a_paused_one() {
    assert_eq!(state::steer(&RULES, &state::start_game(&RULES, 0, 0.0, 0), Direction::Up).status, Status::Playing);
    assert_eq!(state::steer(&RULES, &GameState { status: Status::Paused, ..playing() }, Direction::Up).status, Status::Playing);
    let over = GameState { status: Status::Over, ..playing() };
    assert_eq!(state::steer(&RULES, &over, Direction::Up), over);
}

#[test]
fn quick_turns_line_up_and_make_one_per_move() {
    let mut current = GameState { food: Some(cell(0, 0)), ..playing() };
    current = state::steer(&RULES, &state::steer(&RULES, &current, Direction::Up), Direction::Left);
    assert_eq!(current.turns, vec![Direction::Up, Direction::Left]);
    current = moves(current, 2);
    assert_eq!(current.snake[0], cell(4, 6));
    assert_eq!(current.direction, Direction::Left);
    assert!(current.turns.is_empty());
}

#[test]
fn a_u_turn_is_ignored_also_against_a_turn_that_still_waits() {
    let start = playing();
    assert_eq!(state::steer(&RULES, &start, Direction::Left), start);
    assert_eq!(state::steer(&RULES, &state::steer(&RULES, &start, Direction::Up), Direction::Down).turns, vec![Direction::Up]);
}

#[test]
fn only_a_few_turns_are_remembered() {
    let mut current = playing();
    for direction in [Direction::Up, Direction::Left, Direction::Down, Direction::Right, Direction::Up] {
        current = state::steer(&RULES, &current, direction);
    }
    assert_eq!(current.turns, vec![Direction::Up, Direction::Left, Direction::Down]);
}

#[test]
fn pause_and_go_on() {
    let paused = state::toggle_pause(&playing());
    assert_eq!(paused.status, Status::Paused);
    assert_eq!(state::toggle_pause(&paused).status, Status::Playing);
    assert_eq!(state::pause(&paused), paused);
    assert_eq!(state::toggle_pause(&state::start_game(&RULES, 0, 0.0, 0)).status, Status::Playing);
}

#[test]
fn a_new_game_keeps_the_best_score() {
    let over = GameState { status: Status::Over, score: 4, best: 9, round: 2, ..playing() };
    let next = state::new_game(&RULES, &over, 0.0);
    assert_eq!(next.status, Status::Ready);
    assert_eq!(next.score, 0);
    assert_eq!(next.best, 9);
    assert_eq!(next.round, 3);
}

#[test]
fn a_speed_of_zero_stops_the_snake_instead_of_crashing() {
    let stuck = snake::Rules { speed_for: |_| 0.0, ..RULES };
    let start = GameState { food: Some(cell(0, 0)), ..playing() };
    assert_eq!(state::advance(&stuck, &start, LONG, 0.0).snake, start.snake);
}
