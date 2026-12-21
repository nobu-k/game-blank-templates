//! Runs Four in a Row on your functions, with the guide beside it:
//!
//!     cargo run -p fourinarow-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(fourinarow::learning(fourinarow_learn::RULES))
}
