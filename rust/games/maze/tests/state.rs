//! The game put together from the finished functions, without the window.

use kit::Random;
use maze::drawing::{draw_maze, maze_from};
use maze::mazes::{carve_walk, watched, winding_maze};
use maze::model::{BestTimes, BumpKind, Cell, Direction, GameState, HOLD_SECONDS, Maze, REPEAT_SECONDS, START, Size, Status};
use maze::{SOLUTION, game, state};

const NO_BEST: BestTimes = [None, None, None];

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

fn ready(size: Size, seed: u64) -> GameState {
    let mut random = Random::seeded(seed);
    state::start_round(&SOLUTION, size, NO_BEST, false, 0, &mut || random.next_f64())
}

fn winding() -> GameState {
    GameState { maze: winding_maze(8), ..ready(Size::Small, 1) }
}

fn openings(maze: &Maze) -> usize {
    let size = maze.len() as i32;
    let mut count = 0;
    for row in 0..size {
        for col in 0..size {
            count += [Direction::Right, Direction::Down].into_iter().filter(|&side| game::can_step(maze, cell(col, row), side)).count();
        }
    }
    count
}

#[test]
fn every_round_carves_a_maze_with_one_way_between_any_two_squares() {
    for size in [Size::Small, Size::Medium, Size::Large] {
        let state = ready(size, 7);
        let squares = size.squares();
        assert_eq!(openings(&state.maze), squares * squares - 1);
        let mut random = Random::seeded(3);
        let mut walk = carve_walk(&state.maze, &mut || random.next_f64());
        walk.sort_by_key(|each| (each.row, each.col));
        walk.dedup();
        assert_eq!(walk.len(), squares * squares);
        let last = squares as i32 - 1;
        assert!(!game::shortest_way(&state.maze, START, cell(last, last)).is_empty());
    }
}

#[test]
fn the_carving_shows_the_same_maze_and_ends_by_itself() {
    let mut random = Random::seeded(3);
    let state = state::start_round(&SOLUTION, Size::Small, NO_BEST, true, 0, &mut || random.next_f64());
    assert_eq!(state.status, Status::Carving);
    let halfway = state::advance(&SOLUTION, &state, Size::Small.carve_seconds() / 2.0);
    assert_eq!(halfway.status, Status::Carving);
    let carving = halfway.carving.as_ref().unwrap();
    assert!(carving.walk.contains(carving.stack.last().unwrap()));
    let almost = state::advance(&SOLUTION, &state, Size::Small.carve_seconds() * 0.999);
    assert!(openings(&almost.carving.as_ref().unwrap().maze) >= openings(&state.maze) - 1);
    let done = state::advance(&SOLUTION, &almost, 0.1);
    assert_eq!(done.status, Status::Ready);
    assert_eq!(done.carving, None);
}

#[test]
fn a_key_or_a_click_during_the_carving_only_skips_it() {
    let mut random = Random::seeded(3);
    let state = state::start_round(&SOLUTION, Size::Small, NO_BEST, true, 0, &mut || random.next_f64());
    let pressed = state::press(&SOLUTION, &state, Direction::Right);
    assert_eq!((pressed.player, pressed.status), (START, Status::Ready));
    assert_eq!(state::walk_to(&SOLUTION, &state, cell(1, 0)).status, Status::Ready);
}

#[test]
fn walls_and_the_edge_stop_you_with_a_bump() {
    let state = winding();
    assert_eq!(state::walk(&SOLUTION, &state, Direction::Up).bump.unwrap().kind, BumpKind::Edge);
    assert_eq!(state::walk(&SOLUTION, &state, Direction::Down).bump.unwrap().kind, BumpKind::Wall);
    let moved = state::walk(&SOLUTION, &state, Direction::Right);
    assert_eq!((moved.player, moved.status, moved.steps), (cell(1, 0), Status::Playing, 1));
    assert!(moved.trail[0][1]);
    let twice = state::walk(&SOLUTION, &state::walk(&SOLUTION, &state, Direction::Up), Direction::Up);
    assert_eq!(twice.bump.unwrap().count, 2);
}

#[test]
fn the_clock_runs_from_the_first_step() {
    let state = state::advance(&SOLUTION, &winding(), 5.0);
    assert_eq!(state.seconds, 0.0);
    let state = state::advance(&SOLUTION, &state::walk(&SOLUTION, &state, Direction::Right), 1.25);
    assert_eq!(state.seconds, 1.25);
}

#[test]
fn reaching_the_exit_wins_and_keeps_the_best_time() {
    // The last row of the winding maze is open all the way to the exit.
    let state = GameState { player: cell(6, 7), status: Status::Playing, seconds: 12.34, ..winding() };
    let won = state::walk(&SOLUTION, &state, Direction::Right);
    assert_eq!(won.status, Status::Won);
    assert_eq!(won.seconds, 12.3);
    assert!(won.is_record);
    assert_eq!(won.best[0], Some(12.3));
    let slower = state::walk(&SOLUTION, &GameState { seconds: 20.0, best: won.best, ..state.clone() }, Direction::Right);
    assert!(!slower.is_record);
    assert_eq!(slower.best[0], Some(12.3));
    let helped = state::walk(&SOLUTION, &GameState { seconds: 1.0, ..state::toggle_way(&state) }, Direction::Right);
    assert_eq!(helped.status, Status::Won);
    assert!(!helped.is_record);
    assert_eq!(helped.best, NO_BEST);
}

#[test]
fn holding_a_key_walks_on_and_letting_go_stops() {
    let mut state = state::press(&SOLUTION, &winding(), Direction::Right);
    assert_eq!(state.player, cell(1, 0));
    state = state::advance(&SOLUTION, &state, HOLD_SECONDS - 0.01);
    assert_eq!(state.player, cell(1, 0));
    state = state::advance(&SOLUTION, &state, 0.02);
    assert_eq!(state.player, cell(2, 0));
    state = state::advance(&SOLUTION, &state, REPEAT_SECONDS);
    assert_eq!(state.player, cell(3, 0));
    // A slow frame makes up for three steps at most.
    state = state::advance(&SOLUTION, &state, 10.0);
    assert_eq!(state.player, cell(6, 0));
    state = state::release(&state, Direction::Right);
    assert_eq!(state::advance(&SOLUTION, &state, 1.0).player, cell(6, 0));
}

#[test]
fn the_last_key_pressed_wins_and_releasing_it_goes_back_to_the_other() {
    let mut state = state::press(&SOLUTION, &winding(), Direction::Right);
    state = state::press(&SOLUTION, &state, Direction::Down);
    assert_eq!(state.held, vec![Direction::Right, Direction::Down]);
    state = state::release(&state, Direction::Down);
    assert_eq!(state.held, vec![Direction::Right]);
    assert!(state::release_all(&state).held.is_empty());
}

#[test]
fn clicking_steps_only_to_a_square_next_to_you() {
    let state = winding();
    assert_eq!(state::walk_to(&SOLUTION, &state, cell(1, 0)).player, cell(1, 0));
    let far = state::walk_to(&SOLUTION, &state, cell(3, 3));
    assert_eq!((far.player, far.bump.unwrap().kind), (START, BumpKind::Far));
    assert_eq!(state::walk_to(&SOLUTION, &state, START), state);
}

#[test]
fn a_new_round_keeps_the_best_times() {
    let state = GameState { best: [Some(9.5), None, None], round: 4, ..winding() };
    let mut random = Random::seeded(2);
    let following = state::new_round(&SOLUTION, &state, Size::Large, false, &mut || random.next_f64());
    assert_eq!((following.size, following.best[0], following.round, following.maze.len()), (Size::Large, Some(9.5), 5, 20));
}

fn endless_carving(size: usize, random: &mut dyn FnMut() -> f64) -> Maze {
    loop {
        random();
        if size == 0 {
            return Vec::new();
        }
    }
}

#[test]
#[should_panic(expected = "more than 256 times")]
fn a_carving_that_keeps_asking_for_random_numbers_stops_with_a_message() {
    let rules = maze::Rules { carve_maze: endless_carving, ..SOLUTION };
    let mut random = Random::seeded(1);
    state::start_round(&rules, Size::Small, NO_BEST, false, 0, &mut || random.next_f64());
}

/// A search that doesn't mark what it has seen: it goes back and forth forever.
fn endless_search(maze: &Maze, start: Cell, _end: Cell) -> Vec<Cell> {
    let mut queue = vec![start];
    let mut i = 0;
    while i < queue.len() {
        for direction in maze::model::DIRECTIONS {
            if game::can_step(maze, queue[i], direction) {
                queue.push(game::neighbor(queue[i], direction));
            }
        }
        i += 1;
    }
    Vec::new()
}

#[test]
fn a_search_that_goes_back_and_forth_forever_stops_with_a_message() {
    let maze = winding_maze(4);
    let stopped = kit::checks::catch_quietly(|| watched(4, || endless_search(&maze, START, cell(3, 3))));
    assert!(stopped.unwrap_err().contains("shortest_way looked at the maze more than 640 times"));
    // The finished search stays well inside the limit, even on the biggest maze.
    let large = ready(Size::Large, 5).maze;
    assert!(!watched(20, || game::shortest_way(&large, START, cell(19, 19))).is_empty());
    // And outside a watch, nothing is counted.
    assert!(!game::shortest_way(&large, START, cell(19, 19)).is_empty());
}

#[test]
fn drawings_read_and_write_the_same_maze() {
    let drawing = draw_maze(&winding_maze(3));
    assert_eq!(draw_maze(&maze_from(&drawing)), drawing);
    assert_eq!(drawing.lines().nth(1), Some("|           |"));
}
