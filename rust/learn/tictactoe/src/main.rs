//! Runs Tic-Tac-Toe on your functions, with the guide beside it:
//!
//!     cargo run -p tictactoe-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(tictactoe::learning(tictactoe_learn::RULES))
}
