//! Runs SameGame on your functions, with the guide beside it:
//!
//!     cargo run -p samegame-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(samegame::learning(samegame_learn::RULES))
}
