//! Runs Maze on your functions, with the guide beside it:
//!
//!     cargo run -p maze-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(maze::learning(maze_learn::RULES))
}
