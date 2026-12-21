use std::collections::{BTreeMap, HashMap, VecDeque};

use fifteen::model::Tiles;
use fifteen::puzzles::{draw, is_complete, is_solvable, puzzle_from};
use fifteen::{SOLUTION as RULES, game, state};

fn no_best() -> BTreeMap<usize, u32> {
    BTreeMap::new()
}

/// Always the same series of numbers from 0 up to 1.
fn fixed_random(mut seed: u64) -> impl FnMut() -> f64 {
    move || {
        seed = seed * 16807 % 2147483647;
        (seed - 1) as f64 / 2147483646.0
    }
}

/// The fewest single slides that solve a 3 × 3 puzzle, as indexes to click.
fn solve_small(start: &Tiles) -> Vec<usize> {
    let goal = state::solved_tiles(3);
    let mut came_from: HashMap<Tiles, Option<(Tiles, usize)>> = HashMap::from([(start.clone(), None)]);
    let mut frontier = VecDeque::from([start.clone()]);
    while let Some(tiles) = frontier.pop_front() {
        if came_from.contains_key(&goal) {
            break;
        }
        for index in 0..9 {
            if !game::can_slide(&tiles, index, 3) {
                continue;
            }
            let after = game::slide(tiles.clone(), index);
            if came_from.contains_key(&after) {
                continue;
            }
            came_from.insert(after.clone(), Some((tiles.clone(), index)));
            frontier.push_back(after);
        }
    }
    let mut path = Vec::new();
    let mut step = came_from[&goal].clone();
    while let Some((before, index)) = step {
        path.insert(0, index);
        step = came_from[&before].clone();
    }
    path
}

#[test]
fn create_tiles_shuffles_a_puzzle_that_can_be_solved() {
    for size in [3, 4] {
        for seed in 1..=20 {
            let tiles = state::create_tiles(&RULES, size, &mut fixed_random(seed));
            assert_eq!(tiles.len(), size * size);
            assert!(is_complete(&tiles));
            assert!(is_solvable(&tiles, size));
            assert!(!game::is_solved(&tiles));
        }
    }
}

#[test]
fn count_moves_counts_every_tile_that_slid_but_not_the_gap() {
    let start = puzzle_from("1 2 3 4 . 5 6 7 8");
    assert_eq!(state::count_moves(&start, &start), 0);
    assert_eq!(state::count_moves(&start, &puzzle_from("1 2 3 4 5 . 6 7 8")), 1);
    assert_eq!(state::count_moves(&start, &puzzle_from("1 . 3 4 2 5 6 7 8")), 1);
    let line = puzzle_from(". 1 2 3 4 5 6 7 8");
    assert_eq!(state::count_moves(&line, &puzzle_from("1 2 . 3 4 5 6 7 8")), 2);
}

#[test]
fn slides_whole_lines_counts_each_tile_and_starts_the_clock() {
    let start = state::start_game(&RULES, 3, puzzle_from(". 1 2 3 4 5 6 7 8"), no_best());
    let next = state::slide(&RULES, &start, 2, 5.0);
    assert_eq!(draw(&next.tiles, 3), "1 2 .\n3 4 5\n6 7 8");
    assert_eq!(next.moves, 2);
    assert_eq!(next.started_at, Some(5.0));
    assert_eq!(next.previous, Some(start.tiles.clone()));

    let later = state::slide(&RULES, &next, 5, 9.0);
    assert_eq!(later.moves, 3);
    assert_eq!(later.started_at, Some(5.0));
}

#[test]
fn ignores_clicks_on_tiles_that_cant_move_and_on_the_gap() {
    let start = state::start_game(&RULES, 3, puzzle_from("1 2 3 4 . 5 6 7 8"), no_best());
    assert_eq!(state::slide(&RULES, &start, 0, 1.0), start);
    assert_eq!(state::slide(&RULES, &start, 4, 1.0), start);
}

#[test]
fn stops_the_clock_and_records_the_fewest_moves_when_solved() {
    let start = state::start_game(&RULES, 3, puzzle_from("1 2 3 4 5 6 7 . 8"), no_best());
    let won = state::slide(&RULES, &start, 8, 7.0);
    assert_eq!(won.solved_at, Some(7.0));
    assert!(won.is_record);
    assert_eq!(won.best, BTreeMap::from([(3, 1)]));
    assert_eq!(state::slide(&RULES, &won, 7, 8.0), won);
}

#[test]
fn keeps_a_better_best() {
    let start = state::start_game(&RULES, 3, puzzle_from("1 2 3 4 5 6 . 7 8"), BTreeMap::from([(3, 1), (4, 50)]));
    let won = state::slide(&RULES, &start, 8, 1.0);
    assert_eq!(won.solved_at, Some(1.0));
    assert!(!won.is_record);
    assert_eq!(won.best, BTreeMap::from([(3, 1), (4, 50)]));
}

#[test]
fn doesnt_count_a_puzzle_that_started_out_solved() {
    let start = state::start_game(&RULES, 3, state::solved_tiles(3), no_best());
    assert!(start.started_solved);
    let out = state::slide(&RULES, &start, 7, 1.0);
    let back = state::slide(&RULES, &out, 8, 2.0);
    assert_eq!(back.solved_at, Some(2.0));
    assert!(!back.is_record);
    assert_eq!(back.best, no_best());
}

#[test]
fn restarts_from_the_same_tiles_and_starts_new_games_keeping_the_best() {
    let start = state::start_game(&RULES, 3, puzzle_from("1 2 3 4 5 6 7 . 8"), BTreeMap::from([(3, 9)]));
    let moved = state::slide(&RULES, &start, 6, 1.0);
    assert_eq!(state::restart(&RULES, &moved), start);

    let fresh = state::new_game(&RULES, &moved, 4, state::solved_tiles(4));
    assert_eq!(fresh.size, 4);
    assert_eq!(fresh.moves, 0);
    assert_eq!(fresh.best, BTreeMap::from([(3, 9)]));
}

#[test]
fn plays_a_shuffled_8_puzzle_through_to_the_end() {
    let mut current = state::start_game(&RULES, 3, state::create_tiles(&RULES, 3, &mut fixed_random(42)), no_best());
    let path = solve_small(&current.tiles);
    for (move_number, &index) in path.iter().enumerate() {
        assert_eq!(current.solved_at, None);
        assert_ne!(game::find_gap(&current.tiles), index);
        current = state::slide(&RULES, &current, index, (move_number + 1) as f64);
    }
    assert_eq!(current.moves as usize, path.len());
    assert_eq!(current.solved_at, Some(path.len() as f64));
    assert_eq!(current.best[&3] as usize, path.len());
}
