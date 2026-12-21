//! The game put together from the finished functions.

use std::collections::BTreeMap;

use flood::drawing::{board_from, draw};
use flood::model::{Board, COLORS, CORNER, Cell, GameState, LastMove, MOVE_LIMITS, SIZES};
use flood::{SOLUTION, game, state};
use kit::Random;

const BOARD: &str = "
0 0 1 2
1 0 0 2
1 1 0 2
2 0 0 0";

fn start(drawing: &str) -> GameState {
    let board = board_from(drawing);
    state::start_game(board.len(), board, BTreeMap::new())
}

fn random(seed: u64) -> impl FnMut() -> f64 {
    let mut random = Random::seeded(seed);
    move || random.next_f64()
}

#[test]
fn every_size_gets_a_square_board_of_all_colors() {
    for size in SIZES {
        let board = state::create_board(&SOLUTION, size, &mut random(size as u64));
        assert_eq!(board.len(), size);
        assert!(board.iter().all(|squares| squares.len() == size));
        assert!(board.iter().flatten().all(|&color| color < COLORS));
        for color in 0..COLORS {
            assert!(board.iter().flatten().any(|&each| each == color), "color {color} on the {size} board");
        }
    }
    assert_eq!(SIZES.map(state::move_limit), MOVE_LIMITS);
}

#[test]
fn picking_a_color_floods_the_region() {
    let next = state::pick(&SOLUTION, &start(BOARD), 1);
    assert_eq!(draw(&next.board), "1 1 1 2\n1 1 1 2\n1 1 1 2\n2 1 1 1");
    assert_eq!(next.moves, 1);
    assert_eq!(next.last, Some(LastMove { color: 1, gained: 4 }));
    assert_eq!(next.start, board_from(BOARD), "restart goes back to the first board");
}

#[test]
fn a_square_picks_its_color() {
    let next = state::pick_at(&SOLUTION, &start(BOARD), Cell { col: 3, row: 0 });
    assert_eq!(game::color_at(&next.board, CORNER), 2);
    let outside = state::pick_at(&SOLUTION, &start(BOARD), Cell { col: 4, row: 0 });
    assert_eq!(outside, start(BOARD));
}

#[test]
fn the_region_own_color_and_no_color_do_nothing() {
    let game = start(BOARD);
    assert_eq!(state::pick(&SOLUTION, &game, 0), game);
    assert_eq!(state::pick(&SOLUTION, &game, COLORS), game);
}

#[test]
fn filling_the_board_wins_and_keeps_the_best() {
    let game = start("0 1\n1 1");
    let won = state::pick(&SOLUTION, &game, 1);
    assert!(state::is_over(&SOLUTION, &won));
    assert!(!state::is_lost(&SOLUTION, &won));
    assert!(won.is_record);
    assert_eq!(won.best.get(&2), Some(&1));
    assert_eq!(state::pick(&SOLUTION, &won, 0), won, "no picks after the end");
    let again = state::pick(&SOLUTION, &state::restart(&won), 1);
    assert!(!again.is_record, "the same number of moves is no record");
}

#[test]
fn running_out_of_moves_loses() {
    let mut game = state::start_game(10, (0..10).map(|row| (0..10).map(|col| ((col + row) % 6) as u8).collect()).collect(), BTreeMap::new());
    for turn in 0..MOVE_LIMITS[0] {
        assert!(!state::is_over(&SOLUTION, &game));
        game = state::pick(&SOLUTION, &game, [4, 5][turn as usize % 2]);
    }
    assert!(state::is_lost(&SOLUTION, &game));
    assert_eq!(state::pick(&SOLUTION, &game, 1), game);
    let again = state::restart(&game);
    assert_eq!((again.moves, &again.board), (0, &game.start));
}

#[test]
fn the_hint_is_the_best_color() {
    let game = state::show_hint(&SOLUTION, &start(BOARD));
    assert_eq!(game.hint, Some(game::best_color(&game.board)));
    assert_eq!(state::pick(&SOLUTION, &game, 1).hint, None, "a move clears the hint");
}

#[test]
fn a_new_game_keeps_the_best_and_can_change_size() {
    let mut game = start(BOARD);
    game.best.insert(14, 20);
    let next = state::new_game(&SOLUTION, &game, 18, &mut random(1));
    assert_eq!((next.size, next.board.len(), next.moves), (18, 18, 0));
    assert_eq!(next.best.get(&14), Some(&20));
}

#[test]
fn following_the_hints_fills_some_boards_of_every_size() {
    for size in SIZES {
        let mut wins = 0;
        for seed in 16..20 {
            let mut game = state::new_game(&SOLUTION, &start(BOARD), size, &mut random(seed));
            while !state::is_over(&SOLUTION, &game) {
                let color = game::best_color(&game.board);
                game = state::pick(&SOLUTION, &game, color);
            }
            wins += usize::from(game::is_one_color(&game.board));
        }
        assert!(wins > 0, "no wins on the {size} board");
    }
}

/// region calls itself once for every square it takes in, so on a board of
/// one color the calls go 324 deep. That has to fit, in a debug build too.
#[test]
fn the_region_of_the_largest_board_can_be_the_whole_board() {
    let board: Board = vec![vec![3; 18]; 18];
    assert_eq!(game::region(&board).len(), 324);
    assert_eq!(game::region_size_after(&board, 1), 324);
    let winding: Board = (0..18)
        .map(|row| {
            (0..18)
                .map(|col| {
                    u8::from(if row % 4 == 1 {
                        col != 17
                    } else if row % 4 == 3 {
                        col != 0
                    } else {
                        false
                    })
                })
                .collect()
        })
        .collect();
    assert_eq!(game::region(&winding).len(), 18 * 18 - 9 * 17, "a snake of 171 squares");
}
