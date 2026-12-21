//! Runs Flood on your functions, with the guide beside it:
//!
//!     cargo run -p flood-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(flood::learning(flood_learn::RULES))
}
