//! Runs the 15 Puzzle on your functions, with the guide beside it:
//!
//!     cargo run -p fifteen-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(fifteen::learning(fifteen_learn::RULES))
}
