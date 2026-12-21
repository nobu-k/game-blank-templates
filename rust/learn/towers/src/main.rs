//! Runs Towers on your functions, with the guide beside it:
//!
//!     cargo run -p towers-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(towers::learning(towers_learn::RULES))
}
