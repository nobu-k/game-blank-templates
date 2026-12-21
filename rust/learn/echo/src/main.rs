//! Runs Echo on your functions, with the guide beside it:
//!
//!     cargo run -p echo-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(echo::learning(echo_learn::RULES))
}
