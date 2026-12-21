//! Runs Twenty-One on your functions, with the guide beside it:
//!
//!     cargo run -p twentyone-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(twentyone::learning(twentyone_learn::RULES))
}
