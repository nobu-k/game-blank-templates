# Sudoku, step by step

`cargo run -p sudoku-learn`, then open the files in `src/` in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `row_of` | A click lights up the cell's row | Dividing whole numbers, `/` |
| 2 | `col_of` | ... and its column | `%`, what's left over |
| 3 | `box_of` | ... and its 3 × 3 box | Using your own functions |
| 4 | `set_value` | You can write digits into the grid | Arrays, `Copy`, `mut` |
| 5 | `toggle_mark` | Pencil marks | Ownership, `contains`, `retain`, `push` |
| 6 | `peers` | A new digit rubs out the same pencil marks around it | Loops, `\|\|` |
| 7 | `conflicts` | Clashing digits turn red | `any`, putting functions together |
| 8 | `candidates` | Fill marks pencils in the digits that fit | Ranges, building a Vec |
| 9 | `single_candidate` | Hint fills in a cell | Stopping early, `Option` |
| 10 | `is_solved` | The game ends and remembers your best time | Combining conditions |
| 11 | `solve` | Give up shows the solution | Recursion, backtracking (the hard one) |

Nobody has to write a puzzle generator: the puzzles are in
[`games/sudoku/src/puzzles.rs`](../../games/sudoku/src/puzzles.rs), the same
ones as in the web version. Each has exactly one solution.
