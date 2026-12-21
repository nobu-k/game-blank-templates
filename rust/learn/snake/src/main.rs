//! Runs Snake on your functions, with the guide beside it:
//!
//!     cargo run -p snake-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(snake::learning(snake_learn::RULES))
}
