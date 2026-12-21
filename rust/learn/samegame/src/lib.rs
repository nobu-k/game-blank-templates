//! Your SameGame functions, one file per step. Open them in order:
//! src/step01_random_color.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports, and starters are
// deliberately too simple. That's fine.
#![allow(unused, clippy::len_zero)]

pub mod step01_random_color;
pub mod step02_tile_at;
pub mod step03_remove_from_column;
pub mod step04_neighbors_of;
pub mod step05_matching_neighbors;
pub mod step06_group_at;
pub mod step07_is_removable;
pub mod step08_close_gaps;
pub mod step09_count_tiles;
pub mod step10_group_score;
pub mod step11_has_moves;
pub mod step12_clamp_cell;
pub mod step13_undo;

/// The game runs on these: your functions.
pub const RULES: samegame::Rules = samegame::Rules {
    random_color: step01_random_color::random_color,
    tile_at: step02_tile_at::tile_at,
    remove_from_column: step03_remove_from_column::remove_from_column,
    neighbors_of: step04_neighbors_of::neighbors_of,
    matching_neighbors: step05_matching_neighbors::matching_neighbors,
    group_at: step06_group_at::group_at,
    is_removable: step07_is_removable::is_removable,
    close_gaps: step08_close_gaps::close_gaps,
    count_tiles: step09_count_tiles::count_tiles,
    group_score: step10_group_score::group_score,
    has_moves: step11_has_moves::has_moves,
    clamp_cell: step12_clamp_cell::clamp_cell,
    undo: step13_undo::undo,
};
