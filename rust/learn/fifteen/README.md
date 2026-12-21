# 15 Puzzle, step by step

`cargo run -p fifteen-learn`, then open the files in `src/` in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `cell_of` | The tiles sit in rows instead of one long line | Dividing, `%` and `as` |
| 2 | `find_gap` | Tile 1 comes back, and the gap is in its corner | Searching a slice |
| 3 | `slide` | A click makes a tile jump into the gap | Owned values, swapping |
| 4 | `can_slide` | Only tiles next to the gap can move | Rows and columns, `abs` |
| 5 | `format_time` | The timer shows minutes and seconds | Dividing again, `format!` |
| 6 | `is_solved` | The game notices when you've solved it | Loops that stop early |
| 7 | `shuffle` | New game shuffles the tiles: a real puzzle | Random choices, closures |
| 8 | `tile_for_arrow` | You can play with the arrow keys | Directions, `Option` |
| 9 | `slide_line` | A click slides a whole row or column at once | Putting your functions together |

Stuck? Every solution is in [`games/fifteen/src/game.rs`](../../games/fifteen/src/game.rs),
under the same name. Step 7 explains why the puzzle is shuffled with random
slides: half of all orders of the tiles can't be solved. `is_solvable` in
[`games/fifteen/src/puzzles.rs`](../../games/fifteen/src/puzzles.rs) shows the rule.
