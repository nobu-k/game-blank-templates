//! Runs Reversi on your functions, with the guide beside it:
//!
//!     cargo run -p reversi-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(reversi::learning(reversi_learn::RULES))
}
