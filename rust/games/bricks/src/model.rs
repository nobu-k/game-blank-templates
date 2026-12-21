//! The shapes of Bricks' data, and the numbers that define the game.

/// The field, in units. x counts from the left wall to the right, and y from
/// the top down, the way the screen does.
pub const WIDTH: f64 = 480.0;
pub const HEIGHT: f64 = 360.0;

pub const BALL_RADIUS: f64 = 6.0;

pub const PADDLE_WIDTH: f64 = 72.0;
pub const PADDLE_HEIGHT: f64 = 10.0;
/// Where the top of the paddle is.
pub const PADDLE_Y: f64 = 328.0;
/// How fast the keys move the paddle, in units a second.
pub const PADDLE_SPEED: f64 = 480.0;

/// How far from straight up the ball goes when it meets an end of the paddle:
/// 60 degrees. sin and cos take angles in radians, where half a turn is PI.
pub const MAX_ANGLE: f64 = std::f64::consts::PI / 3.0;

pub const BRICK_COLS: u32 = 10;
pub const BRICK_ROWS: u32 = 5;
pub const BRICK_WIDTH: f64 = 44.0;
pub const BRICK_HEIGHT: f64 = 18.0;
/// The space between two bricks, across and down.
pub const BRICK_GAP: f64 = 4.0;
/// Where the top left corner of the top left brick is.
pub const WALL_LEFT: f64 = 2.0;
pub const WALL_TOP: f64 = 40.0;

pub const LIVES: u32 = 3;

/// The ball: where its middle is, and how far it moves in a second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ball {
    pub x: f64,
    pub y: f64,
    /// Units a second to the right. Below 0, the ball goes left.
    pub vx: f64,
    /// Units a second down. Below 0, the ball goes up.
    pub vy: f64,
}

/// A rectangle by its top left corner and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brick {
    /// 0 is the top row. The row sets the color, the mark and the points.
    pub row: u32,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Brick {
    /// The rectangle the brick fills, for functions that take a Rect.
    pub fn rect(&self) -> Rect {
        Rect { x: self.x, y: self.y, width: self.width, height: self.height }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// The ball waits on the paddle to be launched.
    Serve,
    /// The ball is moving.
    Playing,
    /// Stopped, and can go on.
    Paused,
    /// Out of balls.
    Over,
}

/// Why the ball waits on the paddle: a new game, a lost ball or a new level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Serve {
    Start,
    Missed,
    Cleared,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub ball: Ball,
    /// Where the middle of the paddle is.
    pub paddle: f64,
    /// Which way the keys push the paddle: -1 left, 0 not at all, 1 right.
    pub steer: i8,
    /// The bricks still standing.
    pub bricks: Vec<Brick>,
    /// The last few bricks broken, oldest first, so the screen can burst them.
    pub broken: Vec<Brick>,
    /// How many bricks this game has broken.
    pub hits: u32,
    pub lives: u32,
    pub level: u32,
    pub score: u32,
    pub best: u32,
    pub status: Status,
    pub serve: Serve,
    /// Whether this game ended with a new best score.
    pub is_record: bool,
}
