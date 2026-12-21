//! Runs Code Breaker on your functions, with the guide beside it:
//!
//!     cargo run -p codebreaker-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(codebreaker::learning(codebreaker_learn::RULES))
}
