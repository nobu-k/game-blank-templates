//! Runs Doubles on your functions, with the guide beside it:
//!
//!     cargo run -p doubles-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(doubles::learning(doubles_learn::RULES))
}
