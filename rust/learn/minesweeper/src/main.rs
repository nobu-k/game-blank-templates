//! Runs Minesweeper on your functions, with the guide beside it:
//!
//!     cargo run -p minesweeper-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(minesweeper::learning(minesweeper_learn::RULES))
}
