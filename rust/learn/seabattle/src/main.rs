//! Runs Sea Battle on your functions, with the guide beside it:
//!
//!     cargo run -p seabattle-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(seabattle::learning(seabattle_learn::RULES))
}
