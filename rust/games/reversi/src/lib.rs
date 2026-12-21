//! Reversi: trap your opponent's discs between yours to flip them. Most discs wins.
//!
//! The rules are small functions, the ones learners write in learn/reversi.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod drawing;
pub mod game;
pub mod model;
pub mod saved;
pub mod state;
pub mod steps;

use kit::egui::{Painter, Rect, Stroke, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Board, Cell, Direction, DiscCounts, Player};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub piece_at: fn(&Board, Cell) -> Option<Player>,
    pub next_cell: fn(Cell, Direction) -> Cell,
    pub place_discs: fn(Board, &[Cell], Player) -> Board,
    pub flips_in_direction: fn(&Board, Cell, Direction, Player) -> Vec<Cell>,
    pub flips_for: fn(&Board, Cell, Player) -> Vec<Cell>,
    pub legal_moves: fn(&Board, Player) -> Vec<Cell>,
    pub count_discs: fn(&Board) -> DiscCounts,
    pub next_player: fn(&Board, Player) -> Option<Player>,
    pub most_flips: fn(&Board, Player) -> Option<Cell>,
    pub square_value: fn(Cell) -> i32,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    piece_at: game::piece_at,
    next_cell: game::next_cell,
    place_discs: game::place_discs,
    flips_in_direction: game::flips_in_direction,
    flips_for: game::flips_for,
    legal_moves: game::legal_moves,
    count_discs: game::count_discs,
    next_player: game::next_player,
    most_flips: game::most_flips,
    square_value: game::square_value,
};

pub const META: Meta = Meta {
    id: "reversi",
    title: "Reversi",
    blurb: "Trap your opponent’s discs between yours to flip them. Most discs wins.",
    order: 100,
    icon,
};

/// What a square of the icon shows: a disc, or a dot where yellow could play.
#[derive(Clone, Copy)]
enum IconSquare {
    Disc(Player),
    Move,
    Empty,
}

/// A corner of a game: solid yellow discs, purple rings, and a move to make.
fn icon(painter: &Painter, rect: Rect) {
    use IconSquare::{Disc, Empty, Move};
    use Player::{Purple, Yellow};
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let squares = [[Disc(Yellow), Disc(Purple), Empty], [Disc(Purple), Disc(Yellow), Disc(Yellow)], [Move, Disc(Purple), Disc(Yellow)]];
    let unit = rect.width() / 64.0;
    for (y, row) in squares.iter().enumerate() {
        for (x, &square) in row.iter().enumerate() {
            let min = rect.min + vec2(8.0 + x as f32 * 16.0, 8.0 + y as f32 * 16.0) * unit;
            let tile = Rect::from_min_size(min, vec2(15.0, 15.0) * unit);
            painter.rect_filled(tile, 3.0 * unit, theme::BOARD_LINE);
            let center = tile.center();
            match square {
                Disc(Yellow) => {
                    painter.circle_filled(center, 5.75 * unit, theme::YELLOW);
                }
                Disc(Purple) => {
                    painter.circle_stroke(center, 4.4 * unit, Stroke::new(2.9 * unit, theme::PURPLE));
                }
                Move => {
                    painter.circle_filled(center, 2.0 * unit, theme::mix(theme::BOARD_LINE, theme::YELLOW, 0.6));
                }
                Empty => {}
            }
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
        folder: "learn/reversi",
        package: "reversi-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
