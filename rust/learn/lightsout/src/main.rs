//! Runs Lights Out on your functions, with the guide beside it:
//!
//!     cargo run -p lightsout-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(lightsout::learning(lightsout_learn::RULES))
}
