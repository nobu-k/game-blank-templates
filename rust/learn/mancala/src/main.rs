//! Runs Mancala on your functions, with the guide beside it:
//!
//!     cargo run -p mancala-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(mancala::learning(mancala_learn::RULES))
}
