//! Checkers: move diagonally and jump over your opponent's pieces to take them.
//! Reach the far side to crown a king.
//!
//! The rules are small functions, the ones learners write in learn/checkers.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod drawing;
pub mod game;
pub mod model;
pub mod pieces;
pub mod saved;
pub mod state;
pub mod steps;

use kit::egui::{Color32, Painter, Rect, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Board, Cell, Direction, Move, Piece, PieceCounts, Player, Square};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub is_dark_square: fn(Cell) -> bool,
    pub start_board: fn() -> Board,
    pub piece_at: fn(&Board, Cell) -> Square,
    pub forward_directions: fn(Piece) -> Vec<Direction>,
    pub simple_moves: fn(&Board, Cell) -> Vec<Move>,
    pub jumps_from: fn(&Board, Cell) -> Vec<Move>,
    pub apply_move: fn(Board, Move) -> Board,
    pub legal_moves: fn(&Board, Player) -> Vec<Move>,
    pub winner: fn(&Board, Player) -> Option<Player>,
    pub count_pieces: fn(&Board) -> PieceCounts,
    pub choose_move: fn(&Board, Player, f64) -> Option<Move>,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    is_dark_square: game::is_dark_square,
    start_board: game::start_board,
    piece_at: game::piece_at,
    forward_directions: game::forward_directions,
    simple_moves: game::simple_moves,
    jumps_from: game::jumps_from,
    apply_move: game::apply_move,
    legal_moves: game::legal_moves,
    winner: game::winner,
    count_pieces: game::count_pieces,
    choose_move: game::choose_move,
};

pub const META: Meta = Meta {
    id: "checkers",
    title: "Checkers",
    blurb: "Move diagonally and jump over your opponent’s pieces to take them. Reach the far side to crown a king.",
    order: 105,
    icon,
};

/// What a square of the icon shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum IconSquare {
    Empty,
    Yellow,
    Blue,
    King,
}

/// The icon's crown, around the middle of its piece.
const ICON_CROWN: [(f32, f32); 7] = [(-3.2, 2.2), (-3.6, -1.8), (-1.7, -0.2), (0.0, -3.0), (1.7, -0.2), (3.6, -1.8), (3.2, 2.2)];

/// A corner of a board: yellow pieces, blue rings, and a yellow king.
fn icon(painter: &Painter, rect: Rect) {
    use IconSquare::{Blue, Empty, King, Yellow};
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let squares = [[Empty, Blue, Empty], [King, Empty, Blue], [Empty, Yellow, Empty]];
    let unit = rect.width() / 64.0;
    for (y, row) in squares.iter().enumerate() {
        for (x, &square) in row.iter().enumerate() {
            let min = rect.min + vec2(8.0 + x as f32 * 16.0, 8.0 + y as f32 * 16.0) * unit;
            let tile = Rect::from_min_size(min, vec2(16.0, 16.0) * unit);
            let color = if (x + y) % 2 == 1 { pieces::SQUARE_DARK } else { pieces::SQUARE_LIGHT };
            painter.rect_filled(tile, 0.0, color);
            let center = tile.center();
            match square {
                Yellow | King => {
                    painter.circle_filled(center, 6.5 * unit, theme::YELLOW);
                }
                Blue => {
                    pieces::ring(painter, center, 5.0 * unit, 3.0 * unit, theme::BLUE);
                }
                Empty => {}
            }
            if square == King {
                let points: Vec<_> = ICON_CROWN.iter().map(|&(px, py)| center + vec2(px, py) * unit).collect();
                pieces::fill_star(painter, &points, center + vec2(0.0, 1.6) * unit, theme::YELLOW_INK, Color32::TRANSPARENT, 0.0);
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
        folder: "learn/checkers",
        package: "checkers-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
