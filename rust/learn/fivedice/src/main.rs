//! Runs Five Dice on your functions, with the guide beside it:
//!
//!     cargo run -p fivedice-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(fivedice::learning(fivedice_learn::RULES))
}
