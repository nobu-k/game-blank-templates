//! Runs Peg Solitaire on your functions, with the guide beside it:
//!
//!     cargo run -p pegsolitaire-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(pegsolitaire::learning(pegsolitaire_learn::RULES))
}
