//! Runs Sudoku on your functions, with the guide beside it:
//!
//!     cargo run -p sudoku-learn
//!
//! Add -- --check to see your progress in the terminal instead.

fn main() -> kit::Result {
    kit::learn::run(sudoku::learning(sudoku_learn::RULES))
}
