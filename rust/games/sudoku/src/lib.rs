//! Sudoku: fill the grid so that every row, column and box holds the digits 1 to 9 once.
//!
//! The rules are small functions, the ones learners write in learn/sudoku.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod game;
pub mod grids;
pub mod model;
pub mod puzzles;
pub mod state;
pub mod steps;

use kit::egui::{Align2, Painter, Rect, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Grid, Marks, Single};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub row_of: fn(usize) -> usize,
    pub col_of: fn(usize) -> usize,
    pub box_of: fn(usize) -> usize,
    pub set_value: fn(Grid, usize, u8) -> Grid,
    pub toggle_mark: fn(Marks, u8) -> Marks,
    pub peers: fn(usize) -> Vec<usize>,
    pub conflicts: fn(&Grid) -> Vec<usize>,
    pub candidates: fn(&Grid, usize) -> Vec<u8>,
    pub single_candidate: fn(&Grid) -> Option<Single>,
    pub is_solved: fn(&Grid) -> bool,
    pub solve: fn(&Grid) -> Option<Grid>,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    row_of: game::row_of,
    col_of: game::col_of,
    box_of: game::box_of,
    set_value: game::set_value,
    toggle_mark: game::toggle_mark,
    peers: game::peers,
    conflicts: game::conflicts,
    candidates: game::candidates,
    single_candidate: game::single_candidate,
    is_solved: game::is_solved,
    solve: game::solve,
};

pub const META: Meta = Meta {
    id: "sudoku",
    title: "Sudoku",
    blurb: "Fill the grid so that every row, column and box holds the digits 1 to 9 once.",
    order: 130,
    icon,
};

/// One box of a grid being filled in: digits from the puzzle in white, the
/// player's own in blue, and the selected cell in yellow.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let cells = ["4", "", "7", "", "2", "9", "8", "1", ""];
    let entered = [5, 7];
    let scale = rect.width() / 64.0;
    for (index, digit) in cells.iter().enumerate() {
        let min = rect.min + vec2(8.0 + (index % 3) as f32 * 16.0, 8.0 + (index / 3) as f32 * 16.0) * scale;
        let square = Rect::from_min_size(min, vec2(15.0, 15.0) * scale);
        let is_selected = index == 4;
        painter.rect_filled(square, 3.0 * scale, if is_selected { theme::YELLOW } else { theme::BOARD_LINE });
        if !digit.is_empty() {
            let color = if is_selected {
                theme::BOARD
            } else if entered.contains(&index) {
                theme::BLUE
            } else {
                theme::WHITE
            };
            painter.text(square.center(), Align2::CENTER_CENTER, *digit, kit::ui::bold(11.5 * scale), color);
        }
    }
}

/// The game in the list of games.
pub fn entry() -> Entry {
    Entry { meta: META, make: Box::new(|| Box::new(App::new(SOLUTION))) }
}

/// Learning mode, with the learner's functions.
pub fn learning(rules: Rules) -> kit::learn::Setup<Rules> {
    kit::learn::Setup {
        meta: META,
        folder: "learn/sudoku",
        package: "sudoku-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
