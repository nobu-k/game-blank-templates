//! The game put together from the finished functions, without a window.

use kit::Random;
use seabattle::drawing::{cells_of, draw_sea, fleet_problems, ship};
use seabattle::model::{Cell, Direction::*, FLEET, GameState, Level, Phase, Score, Side};
use seabattle::state::{self, Problem};
use seabattle::{SOLUTION, game};

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

fn random(seed: u64) -> impl FnMut() -> f64 {
    let mut random = Random::seeded(seed);
    move || random.next_f64()
}

fn new_state() -> GameState {
    state::start_game(&SOLUTION, Level::Hard, [Score::default(); 2], &mut random(1))
}

/// A battle with both fleets placed at random.
fn battle(seed: u64) -> GameState {
    let placed = state::random_placement(&SOLUTION, &new_state(), &mut random(seed));
    state::start_battle(&placed)
}

#[test]
fn ships_go_where_they_fit_and_undo_takes_the_last_back() {
    let mut game = new_state();
    assert_eq!(state::next_ship(&game, cell(0, 0)).map(|ship| ship.length), Some(5));
    game = state::place(&SOLUTION, &game, cell(0, 0));
    assert_eq!(game.player_fleet, vec![ship(0, 0, 5, Across)]);
    let near = state::next_ship(&game, cell(5, 1)).unwrap();
    assert_eq!(state::placement_problem(&SOLUTION, near, &game.player_fleet), Some(Problem::Touching));
    assert_eq!(state::place(&SOLUTION, &game, cell(5, 1)), game, "touching at a corner");
    let out = state::next_ship(&game, cell(7, 3)).unwrap();
    assert_eq!(state::placement_problem(&SOLUTION, out, &game.player_fleet), Some(Problem::OffTheGrid));
    game = state::turn(&game);
    assert_eq!(game.direction, Down);
    game = state::place(&SOLUTION, &game, cell(9, 6));
    assert_eq!(game.player_fleet[1], ship(9, 6, 4, Down));
    game = state::undo(&game);
    assert_eq!(game.player_fleet.len(), 1);
    assert_eq!(state::start_battle(&game).phase, Phase::Placing, "not with one ship");
}

#[test]
fn random_fleets_are_complete_and_never_touch() {
    for seed in 0..20 {
        let fleet = game::random_fleet(&mut random(seed));
        assert_eq!(fleet.iter().map(|ship| ship.length).collect::<Vec<_>>(), FLEET);
        assert!(fleet_problems(&fleet).is_empty(), "{}", draw_sea(&fleet, &[], &[]));
    }
    let game = battle(3);
    assert_eq!(game.phase, Phase::Battle);
    assert_ne!(game.player_fleet, game.computer_fleet);
}

#[test]
fn players_take_turns_and_never_fire_twice_at_a_square() {
    let mut game = battle(4);
    assert_eq!(state::whose_turn(&SOLUTION, &game), Some(Side::Player));
    assert_eq!(state::computer_fire(&SOLUTION, &game, cell(0, 0)), game, "not the computer's turn");
    game = state::fire(&SOLUTION, &game, cell(2, 2));
    assert_eq!(state::whose_turn(&SOLUTION, &game), Some(Side::Computer));
    assert_eq!(state::fire(&SOLUTION, &game, cell(3, 3)), game, "not your turn");
    game = state::computer_fire(&SOLUTION, &game, cell(5, 5));
    assert_eq!(state::fire(&SOLUTION, &game, cell(2, 2)), game, "fired there before");
    assert_eq!(state::fire(&SOLUTION, &game, cell(10, 2)), game, "off the grid");
    assert_eq!(state::choose_level(&SOLUTION, &game, Level::Easy).level, Level::Hard, "not in battle");
}

#[test]
fn sinking_the_whole_fleet_wins_and_counts() {
    let mut game = battle(5);
    let targets: Vec<Cell> = game.computer_fleet.iter().flat_map(cells_of).collect();
    let misses: Vec<Cell> = state::all_cells().into_iter().filter(|each| !game.player_fleet.iter().flat_map(cells_of).any(|taken| taken == *each)).collect();
    for (index, target) in targets.iter().enumerate() {
        game = state::fire(&SOLUTION, &game, *target);
        if index + 1 < targets.len() {
            game = state::computer_fire(&SOLUTION, &game, misses[index]);
        }
    }
    assert_eq!(state::winner_of(&SOLUTION, &game), Some(Side::Player));
    assert_eq!(state::whose_turn(&SOLUTION, &game), None);
    assert_eq!(game.tally[Level::Hard as usize], Score { wins: 1, losses: 0 });
    let next = state::new_game(&SOLUTION, &game, &mut random(6));
    assert_eq!((next.phase, next.tally), (Phase::Placing, game.tally));
}

#[test]
fn the_computer_can_win_too() {
    let mut game = battle(7);
    let targets: Vec<Cell> = game.player_fleet.iter().flat_map(cells_of).collect();
    let spare: Vec<Cell> = state::all_cells().into_iter().filter(|each| !game.computer_fleet.iter().flat_map(cells_of).any(|taken| taken == *each)).collect();
    for (index, target) in targets.iter().enumerate() {
        game = state::fire(&SOLUTION, &game, spare[index]);
        game = state::computer_fire(&SOLUTION, &game, *target);
    }
    assert_eq!(state::winner_of(&SOLUTION, &game), Some(Side::Computer));
    assert_eq!(game.tally[Level::Hard as usize], Score { wins: 0, losses: 1 });
}

#[test]
fn easy_fires_anywhere_free() {
    let fleet = vec![ship(0, 0, 2, Across)];
    let shots: Vec<Cell> = state::all_cells().into_iter().filter(|each| *each != cell(7, 7)).collect();
    assert_eq!(state::computer_target(&SOLUTION, &fleet, &shots, Level::Easy, &mut random(1)), Some(cell(7, 7)));
}

#[test]
fn hard_hunts_around_a_hit_and_then_along_the_ship() {
    let fleet = vec![ship(3, 3, 4, Across)];
    for seed in 0..10 {
        let around = state::computer_target(&SOLUTION, &fleet, &[cell(4, 3)], Level::Hard, &mut random(seed)).unwrap();
        assert!(game::cells_around(cell(4, 3)).contains(&around), "{around:?}");
        let along = state::computer_target(&SOLUTION, &fleet, &[cell(4, 3), cell(5, 3)], Level::Hard, &mut random(seed)).unwrap();
        assert!([cell(3, 3), cell(6, 3)].contains(&along), "{along:?}");
    }
}

#[test]
fn hard_aims_at_every_other_square_and_not_next_to_sunk_ships() {
    let fleet = vec![ship(0, 0, 2, Across), ship(5, 5, 3, Down)];
    let sunk = cells_of(&fleet[0]);
    for seed in 0..30 {
        let target = state::computer_target(&SOLUTION, &fleet, &sunk, Level::Hard, &mut random(seed)).unwrap();
        assert_eq!((target.col + target.row) % 2, 0, "{target:?}");
        assert!(!game::touches_fleet(&[target], &fleet[..1]), "{target:?}");
    }
    let all = state::all_cells();
    assert_eq!(state::computer_target(&SOLUTION, &fleet, &all, Level::Hard, &mut random(1)), None);
}

#[test]
fn the_tally_and_level_are_kept() {
    kit::storage::use_memory();
    assert_eq!(seabattle::saved::load_level(), Level::Hard);
    assert_eq!(seabattle::saved::load_tally(), [Score::default(); 2]);
    seabattle::saved::save_level(Level::Easy);
    seabattle::saved::save_tally(&[Score { wins: 2, losses: 1 }, Score { wins: 0, losses: 3 }]);
    assert_eq!(seabattle::saved::load_level(), Level::Easy);
    assert_eq!(seabattle::saved::load_tally()[1], Score { wins: 0, losses: 3 });
    kit::storage::set("seabattle.level", 7);
    kit::storage::set("seabattle.tally.easy.wins", -4);
    assert_eq!(seabattle::saved::load_level(), Level::Hard);
    assert_eq!(seabattle::saved::load_tally()[0].wins, 0);
}
