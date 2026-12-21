//! Runs Dots and Boxes on your functions, with the guide beside it:
//!
//!     cargo run -p dotsandboxes-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(dotsandboxes::learning(dotsandboxes_learn::RULES))
}
