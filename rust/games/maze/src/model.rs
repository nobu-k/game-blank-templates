//! The shapes of Maze's data, and the numbers that define the game.

use std::ops::{Index, IndexMut};

use crate::mazes::count_read;

/// A square of the maze. Column 0 is on the left, row 0 at the top. A square
/// outside the maze has numbers too, such as row -1 for one above it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cell {
    pub col: i32,
    pub row: i32,
}

/// A way to step from a square.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

/// The four directions, clockwise from up. Lists of neighbors keep this order.
pub const DIRECTIONS: [Direction; 4] = [Direction::Up, Direction::Right, Direction::Down, Direction::Left];

impl Direction {
    /// The way back: `Direction::Right.opposite()` is `Direction::Left`.
    pub fn opposite(self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Right => Direction::Left,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
        }
    }
}

/// The sides of one square, true where it has a wall. `walls[Direction::Up]`
/// reads a side, and `walls[Direction::Up] = false` knocks its wall down. A wall
/// between two squares belongs to both: it's the Right side of the one on the
/// left and the Left side of the one on the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Walls {
    // Not pub: steps read the sides through walls[direction], which counts
    // the looks while a search is watched (see mazes::watched).
    pub(crate) up: bool,
    pub(crate) right: bool,
    pub(crate) down: bool,
    pub(crate) left: bool,
}

impl Walls {
    /// A wall on every side.
    pub const CLOSED: Walls = Walls { up: true, right: true, down: true, left: true };

    pub fn new(up: bool, right: bool, down: bool, left: bool) -> Walls {
        Walls { up, right, down, left }
    }

    /// A side, for the screen and the drawings: not counted as a look.
    pub(crate) fn has(self, direction: Direction) -> bool {
        match direction {
            Direction::Up => self.up,
            Direction::Right => self.right,
            Direction::Down => self.down,
            Direction::Left => self.left,
        }
    }
}

impl Index<Direction> for Walls {
    type Output = bool;

    #[track_caller]
    fn index(&self, direction: Direction) -> &bool {
        count_read();
        match direction {
            Direction::Up => &self.up,
            Direction::Right => &self.right,
            Direction::Down => &self.down,
            Direction::Left => &self.left,
        }
    }
}

impl IndexMut<Direction> for Walls {
    fn index_mut(&mut self, direction: Direction) -> &mut bool {
        match direction {
            Direction::Up => &mut self.up,
            Direction::Right => &mut self.right,
            Direction::Down => &mut self.down,
            Direction::Left => &mut self.left,
        }
    }
}

/// The squares row by row from the top, each row from left to right, so the
/// square in column col of row row is `maze[row][col]`. A maze has as many
/// rows as columns.
pub type Maze = Vec<Vec<Walls>>;

/// One true or false for each square, also as `visited[row][col]`.
pub type Visited = Vec<Vec<bool>>;

/// Where every round starts: the top-left square. The exit is the bottom-right one.
pub const START: Cell = Cell { col: 0, row: 0 };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Small,
    Medium,
    Large,
}

pub const SIZES: [Size; 3] = [Size::Small, Size::Medium, Size::Large];

impl Size {
    pub fn name(self) -> &'static str {
        ["Small", "Medium", "Large"][self.index()]
    }

    /// For the keys best times are kept under.
    pub fn id(self) -> &'static str {
        ["small", "medium", "large"][self.index()]
    }

    pub fn index(self) -> usize {
        match self {
            Size::Small => 0,
            Size::Medium => 1,
            Size::Large => 2,
        }
    }

    /// How many squares wide, and high, a maze of this size is.
    pub fn squares(self) -> usize {
        [8, 14, 20][self.index()]
    }

    /// About how long the carving of a new maze takes to watch.
    pub fn carve_seconds(self) -> f64 {
        [1.0, 1.5, 2.0][self.index()]
    }
}

/// While an arrow key is held: seconds before the second step, and between the ones after it.
pub const HOLD_SECONDS: f64 = 0.22;
pub const REPEAT_SECONDS: f64 = 0.085;

/// The fastest time for each size in seconds, in the order of SIZES, or None before the first win.
pub type BestTimes = [Option<f64>; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// A new maze is being carved, and you watch.
    Carving,
    /// Waiting for your first step, which starts the clock.
    Ready,
    Playing,
    Won,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BumpKind {
    Wall,
    Edge,
    /// A click on a square that isn't next to you.
    Far,
}

/// What kept the last move from happening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bump {
    pub kind: BumpKind,
    pub direction: Option<Direction>,
    /// Counts the bumps, so the marker shakes again for each one.
    pub count: u32,
}

/// A maze being carved, as the screen shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Carving {
    /// Every square the digger goes to in turn, going back included.
    pub walk: Vec<Cell>,
    /// How far along the walk the digger is; a fraction between two squares.
    pub shown: f64,
    /// Squares per second.
    pub speed: f64,
    /// The maze so far, with the walls behind the digger knocked down.
    pub maze: Maze,
    pub carved: Visited,
    /// The squares from the start to the digger, the way it can go back.
    pub stack: Vec<Cell>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub size: Size,
    pub maze: Maze,
    /// Where you are.
    pub player: Cell,
    /// Every square you've been to this round.
    pub trail: Visited,
    pub steps: u32,
    /// Seconds since your first step.
    pub seconds: f64,
    pub status: Status,
    pub carving: Option<Carving>,
    /// Arrow keys held down, the last one pressed last. You walk its way.
    pub held: Vec<Direction>,
    /// Counts up to the next step taken by holding a key, which comes at REPEAT_SECONDS.
    pub hold_wait: f64,
    pub show_way: bool,
    /// Whether Show way was on at some point this round. Then its time can't be a best.
    pub helped: bool,
    pub best: BestTimes,
    /// Whether this round ended with a new best time.
    pub is_record: bool,
    pub bump: Option<Bump>,
    /// Counts the rounds, so the screen knows when a new maze starts.
    pub round: u32,
}
