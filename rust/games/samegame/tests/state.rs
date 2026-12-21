use std::collections::BTreeMap;

use kit::Random;
use samegame::drawing::{board_from, draw};
use samegame::model::{COLS, Cell, ROWS};
use samegame::{SOLUTION as RULES, game, state};

fn no_best() -> BTreeMap<u8, u32> {
    BTreeMap::from([(3, 0), (4, 0), (5, 0)])
}

#[test]
fn create_board_fills_the_board_with_unique_tiles() {
    let board = state::create_board(&RULES, 3, &mut Random::seeded(7));
    let tiles: Vec<_> = board.iter().flatten().collect();
    assert_eq!(tiles.len(), COLS * ROWS);
    let ids: std::collections::HashSet<_> = tiles.iter().map(|tile| tile.id).collect();
    assert_eq!(ids.len(), COLS * ROWS);
    let colors: std::collections::BTreeSet<_> = tiles.iter().map(|tile| tile.color).collect();
    assert_eq!(colors.into_iter().collect::<Vec<_>>(), vec![0, 1, 2]);
}

#[test]
fn remove_tiles_drops_and_closes_up() {
    let board = board_from("1 . 2\n0 0 0");
    let group = game::group_at(&board, Cell { col: 1, row: 0 });
    assert_eq!(draw(&state::remove_tiles(&RULES, &board, &group), None), "1 2");
}

#[test]
fn a_whole_game_keeps_every_tile_accounted_for() {
    let mut random = Random::seeded(42);
    let mut current = state::start_game(4, state::create_board(&RULES, 4, &mut random), no_best());
    while game::has_moves(&current.present.board) {
        let board = &current.present.board;
        let cell = (0..board.len())
            .flat_map(|col| (0..board[col].len()).map(move |row| Cell { col: col as i32, row: row as i32 }))
            .find(|cell| game::is_removable(&game::group_at(board, *cell)))
            .expect("has_moves said there was a group");
        let before = game::count_tiles(board);
        let size = game::group_at(board, cell).len();
        current = state::remove(&RULES, &current, cell);
        assert_eq!(game::count_tiles(&current.present.board), before - size);
        assert!(current.present.board.iter().all(|column| !column.is_empty()));
    }
    assert_eq!(current.best[&4], current.present.score);
}

#[test]
fn undo_and_restart() {
    let start = state::start_game(3, board_from("0 0 0\n1 1 1"), no_best());
    let first = state::remove(&RULES, &start, Cell { col: 0, row: 0 });
    let second = state::remove(&RULES, &first, Cell { col: 0, row: 0 });
    assert_eq!(second.present.score, 1002);
    assert!(second.present.is_record);
    assert_eq!(game::undo(second.clone()).present, first.present);
    assert_eq!(state::restart(&second).present, start.present);
}
