//! Runs Nonogram on your functions, with the guide beside it:
//!
//!     cargo run -p nonogram-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(nonogram::learning(nonogram_learn::RULES))
}
