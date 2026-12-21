//! Runs Checkers on your functions, with the guide beside it:
//!
//!     cargo run -p checkers-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(checkers::learning(checkers_learn::RULES))
}
