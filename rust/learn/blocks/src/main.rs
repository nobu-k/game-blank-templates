//! Runs Falling Blocks on your functions, with the guide beside it:
//!
//!     cargo run -p blocks-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(blocks::learning(blocks_learn::RULES))
}
