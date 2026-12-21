use blocks::drawing::{draw_well, well_from};
use blocks::model::{
    CLEAR_SECONDS, Cell, Clear, GameState, LOCK_SECONDS, Piece, SHAPES, Shape, Status,
};
use blocks::{SOLUTION as RULES, game, state};

fn playing() -> GameState {
    GameState {
        status: Status::Playing,
        ..state::start_game(&RULES, 0, [0.0, 0.0])
    }
}

/// Advances in steps of a tenth of a second, seconds long.
fn wait(mut current: GameState, seconds: f64) -> GameState {
    let mut time = 0.0;
    while time < seconds - 1e-9 {
        current = state::advance(&RULES, &current, 0.1, 0.0);
        time += 0.1;
    }
    current
}

fn piece(shape: Shape, col: i32, row: i32) -> Piece {
    Piece {
        col,
        row,
        ..state::spawn(shape)
    }
}

/// The columns of the falling piece.
fn cols_of(current: &GameState) -> Vec<i32> {
    game::cells_of(current.piece.unwrap())
        .iter()
        .map(|cell| cell.col)
        .collect()
}

/// An I piece standing up in the third column of its box.
fn upright_i(col: i32, row: i32) -> Piece {
    Piece {
        blocks: [0, 1, 2, 3].map(|each| Cell { col: 2, row: each }),
        ..piece(Shape::I, col, row)
    }
}

fn text(well: &blocks::model::Well) -> String {
    draw_well(well, &[])
}

#[test]
fn start_game_waits_for_the_first_key_with_a_piece_at_the_top_and_the_next_known() {
    let start = state::start_game(&RULES, 7, [0.0, 0.0]);
    assert_eq!(start.status, Status::Ready);
    assert_eq!(start.best, 7);
    assert_eq!(start.well, state::empty_well());
    assert_eq!(start.piece, Some(state::spawn(Shape::I)));
    assert_eq!(start.next, Shape::O);
    assert_eq!(
        start.bag,
        vec![Shape::T, Shape::S, Shape::Z, Shape::J, Shape::L]
    );
}

#[test]
fn every_shape_comes_in_in_the_middle_of_the_top_row() {
    for shape in SHAPES {
        let cells = game::cells_of(state::spawn(shape));
        let low = cells.iter().map(|cell| cell.col).min().unwrap();
        let high = cells.iter().map(|cell| cell.col).max().unwrap();
        assert!((8..=10).contains(&(low + high)), "{shape:?}");
        assert!(cells.iter().map(|cell| cell.row).min().unwrap() <= 1);
    }
}

#[test]
fn advance_does_nothing_unless_the_game_is_being_played() {
    for status in [Status::Ready, Status::Paused, Status::Over] {
        let current = GameState {
            status,
            ..playing()
        };
        assert_eq!(state::advance(&RULES, &current, 1.0, 0.0), current);
    }
}

#[test]
fn the_piece_falls_one_row_a_second_at_level_1() {
    let start = playing();
    let waiting = state::advance(&RULES, &start, 0.6, 0.0);
    assert_eq!(waiting.piece, start.piece);
    let fallen = state::advance(&RULES, &waiting, 0.5, 0.0);
    assert_eq!(fallen.piece.unwrap().row, 1);
    assert!((fallen.wait - 0.1).abs() < 1e-9);
}

#[test]
fn the_piece_falls_at_most_one_row_at_a_time_however_long_the_wait() {
    assert_eq!(
        state::advance(&RULES, &playing(), 10.0, 0.0)
            .piece
            .unwrap()
            .row,
        1
    );
}

#[test]
fn pieces_fall_faster_at_higher_levels() {
    assert_eq!(
        [
            state::level_for(0),
            state::level_for(9),
            state::level_for(10)
        ],
        [1, 1, 2]
    );
    assert!(
        (state::fall_seconds(
            &RULES,
            &GameState {
                lines: 20,
                ..playing()
            }
        ) - 0.5)
            .abs()
            < 1e-9
    );
}

#[test]
fn a_piece_that_lies_on_something_locks_a_moment_later() {
    let start = GameState {
        piece: Some(piece(Shape::O, 4, 18)),
        ..playing()
    };
    let lying = wait(start.clone(), 0.9);
    assert_eq!(lying.piece, start.piece);
    let locked = wait(lying, 0.2);
    assert_eq!(
        text(&locked.well),
        text(&well_from(". . . . O O . . . .\n. . . . O O . . . ."))
    );
    // The next piece comes in, and another shape is lined up.
    assert_eq!(locked.piece, Some(state::spawn(start.next)));
    assert_eq!(locked.next, start.bag[0]);
    assert_eq!(locked.bag, start.bag[1..].to_vec());
}

#[test]
fn locking_waits_lock_seconds_even_when_pieces_fall_fast() {
    let start = GameState {
        piece: Some(piece(Shape::O, 4, 18)),
        lines: 150,
        ..playing()
    };
    assert_eq!(wait(start.clone(), LOCK_SECONDS - 0.1).piece, start.piece);
    assert_ne!(wait(start.clone(), LOCK_SECONDS + 0.1).piece, start.piece);
}

#[test]
fn full_rows_flash_then_go_and_the_next_piece_comes() {
    let gap = well_from(&[". Z Z Z Z Z Z Z Z Z"; 4].join("\n"));
    let start = GameState {
        well: gap,
        piece: Some(piece(Shape::I, -2, 15)),
        ..playing()
    };
    let upright = state::turn(&RULES, &start);
    assert_eq!(cols_of(&upright), vec![0, 0, 0, 0]);
    let dropped = state::hard_drop(&RULES, &upright, 0.0);
    assert_eq!(dropped.piece, None);
    assert_eq!(dropped.clearing, vec![16, 17, 18, 19]);
    assert_eq!((dropped.lines, dropped.score), (4, 1600));
    assert_eq!(
        dropped.last_clear,
        Some(Clear {
            lines: 4,
            points: 1600,
            level: None
        })
    );

    let flashing = state::advance(&RULES, &dropped, CLEAR_SECONDS - 0.05, 0.0);
    assert_eq!(flashing.piece, None);
    let cleared = state::advance(&RULES, &flashing, 0.1, 0.0);
    assert_eq!(cleared.well, state::empty_well());
    assert!(cleared.clearing.is_empty());
    assert_eq!(cleared.piece, Some(state::spawn(start.next)));
}

#[test]
fn clears_score_more_at_higher_levels_and_say_when_the_level_goes_up() {
    let start = GameState {
        well: well_from(". Z Z Z Z Z Z Z Z Z"),
        piece: Some(piece(Shape::I, -2, 0)),
        lines: 19,
        ..playing()
    };
    let dropped = state::hard_drop(&RULES, &state::turn(&RULES, &start), 0.0);
    assert_eq!((dropped.score, dropped.lines), (200, 20));
    assert_eq!(
        dropped.last_clear,
        Some(Clear {
            lines: 1,
            points: 200,
            level: Some(3)
        })
    );
}

#[test]
fn only_full_rows_that_the_piece_landed_in_count() {
    // A full row that is already there, from code still being written in learn/
    let start = GameState {
        well: well_from("Z Z Z Z Z Z Z Z Z Z"),
        piece: Some(piece(Shape::O, 0, 0)),
        ..playing()
    };
    let dropped = state::hard_drop(&RULES, &start, 0.0);
    assert!(dropped.clearing.is_empty());
    assert_eq!(dropped.lines, 0);
    assert_eq!(dropped.piece, Some(state::spawn(start.next)));
}

#[test]
fn the_game_ends_when_a_new_piece_does_not_fit_and_keeps_the_best_score() {
    // A tower in the middle, right up to the second row
    let tower = well_from(&[". . . J J J J . . ."; 19].join("\n"));
    let end = |score: u32| {
        let start = GameState {
            well: tower.clone(),
            piece: Some(piece(Shape::O, 0, 0)),
            score,
            best: 50,
            ..playing()
        };
        state::hard_drop(&RULES, &start, 0.0)
    };
    let over = end(10);
    assert_eq!(over.status, Status::Over);
    assert_eq!((over.best, over.is_record), (50, false));
    assert_eq!((end(90).best, end(90).is_record), (90, true));
}

#[test]
fn the_first_move_starts_a_game_that_waits() {
    let moved = state::move_sideways(&RULES, &state::start_game(&RULES, 0, [0.0, 0.0]), -1);
    assert_eq!(moved.status, Status::Playing);
    assert_eq!(moved.piece.unwrap().col, 2);
}

#[test]
fn pieces_move_sideways_but_not_through_a_wall() {
    let mut current = playing();
    for _ in 0..10 {
        current = state::move_sideways(&RULES, &current, 1);
    }
    assert_eq!(
        game::cells_of(current.piece.unwrap())
            .iter()
            .map(|cell| cell.col)
            .max(),
        Some(9)
    );
}

#[test]
fn a_turn_pushes_the_piece_off_a_wall_to_make_room() {
    let upright = GameState {
        piece: Some(upright_i(-2, 5)),
        ..playing()
    };
    assert_eq!(cols_of(&upright), vec![0, 0, 0, 0]);
    let mut cols = cols_of(&state::turn(&RULES, &upright));
    cols.sort();
    assert_eq!(cols, vec![0, 1, 2, 3]);
}

#[test]
fn a_piece_that_cannot_turn_stays_as_it_is() {
    let shaft = GameState {
        well: well_from(&["J J J J . J J J J J"; 6].join("\n")),
        piece: Some(upright_i(2, 15)),
        ..playing()
    };
    assert_eq!(state::turn(&RULES, &shaft), shaft);
}

#[test]
fn a_soft_drop_goes_down_a_row_or_locks_a_piece_that_lies_on_something() {
    let down = state::soft_drop(
        &RULES,
        &GameState {
            wait: 0.7,
            ..playing()
        },
        0.0,
    );
    assert_eq!(down.piece.unwrap().row, 1);
    assert_eq!(down.wait, 0.0);
    let lying = GameState {
        piece: Some(piece(Shape::O, 0, 18)),
        ..playing()
    };
    let locked = state::soft_drop(&RULES, &lying, 0.0);
    assert_eq!(locked.well[19][0], Some(Shape::O));
    assert_eq!(locked.piece, Some(state::spawn(lying.next)));
}

#[test]
fn a_hard_drop_goes_all_the_way_and_locks() {
    let dropped = state::hard_drop(
        &RULES,
        &GameState {
            piece: Some(piece(Shape::T, 0, 0)),
            ..playing()
        },
        0.0,
    );
    assert_eq!(
        text(&dropped.well),
        text(&well_from(". T . . . . . . . .\nT T T . . . . . . ."))
    );
}

#[test]
fn pause_ignore_moves_while_paused_and_go_on() {
    let paused = state::toggle_pause(&playing());
    assert_eq!(paused.status, Status::Paused);
    assert_eq!(state::move_sideways(&RULES, &paused, 1), paused);
    assert_eq!(state::pause(&paused), paused);
    assert_eq!(state::toggle_pause(&paused).status, Status::Playing);
    let over = GameState {
        status: Status::Over,
        ..playing()
    };
    assert_eq!(state::toggle_pause(&over), over);
    assert_eq!(state::hard_drop(&RULES, &over, 0.0), over);
}

#[test]
fn a_new_game_keeps_the_best_score() {
    let over = GameState {
        status: Status::Over,
        score: 400,
        best: 900,
        lines: 4,
        ..playing()
    };
    let following = state::new_game(&RULES, &over, [0.99, 0.0]);
    assert_eq!(following.status, Status::Ready);
    assert_eq!(
        (following.score, following.lines, following.best),
        (0, 0, 900)
    );
    assert_eq!(following.piece.unwrap().shape, Shape::L);
    assert_eq!(following.next, Shape::I);
}

#[test]
fn a_speed_of_zero_stops_the_piece_instead_of_crashing() {
    let stuck = blocks::Rules {
        speed_for: |_| 0.0,
        ..RULES
    };
    let start = playing();
    assert_eq!(state::advance(&stuck, &start, 5.0, 0.0).piece, start.piece);
}

#[test]
fn the_starters_run_without_crashing() {
    let starters = blocks_learn_starters();
    let mut current = state::start_game(&starters, 0, [0.5, 0.5]);
    current = state::move_sideways(&starters, &current, -1);
    current = state::turn(&starters, &current);
    current = state::soft_drop(&starters, &current, 0.5);
    for _ in 0..100 {
        current = state::advance(&starters, &current, 0.1, 0.5);
        current = state::hard_drop(&starters, &current, 0.5);
    }
    assert_eq!(current.status, Status::Playing);
}

/// The starters' behavior, written out: the game crate can't depend on the learn crate.
fn blocks_learn_starters() -> blocks::Rules {
    blocks::Rules {
        move_piece: |piece, _, _| piece,
        cells_of: |piece| {
            vec![Cell {
                col: piece.col,
                row: piece.row,
            }]
        },
        fits: |_, cells| cells.iter().all(|cell| cell.row < blocks::model::ROWS),
        lock_piece: |well, _| well,
        drop_distance: |_, _| 0,
        rotate: |piece| piece,
        // Tries the piece only where it is, with the starters' cells_of and fits.
        wall_kick: |_, piece| (piece.row < blocks::model::ROWS).then_some(piece),
        full_rows: |_| Vec::new(),
        clear_rows: |well, _| well,
        score_for: |_, _| 0,
        speed_for: |_| 1.0,
        next_from_bag: |bag, _| {
            let shapes: &[Shape] = if bag.is_empty() { &SHAPES } else { bag };
            blocks::model::Draw {
                shape: shapes[0],
                bag: shapes[1..].to_vec(),
            }
        },
    }
}
