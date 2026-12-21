# Doubles, step by step

`cargo run -p doubles-learn`, then open the files in `src/` in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `empty_cells` | Two 2s appear on the empty board | A loop in a loop, `Vec` and `push` |
| 2 | `add_random_tile` | New tiles land on random squares, sometimes a 4 | Random choices, `as` |
| 3 | `slide_row` | The arrows slide the tiles (all of them to the left) | Slices, filling up a `Vec` |
| 4 | `merge_row` | Equal tiles merge into one worth double | Looking at neighbors by index |
| 5 | `move_left` | Score and Best count the merges | Adding up as you go |
| 6 | `rotate` | The right arrow works: the board turns, moves left and turns back | Rows and columns, `rev` |
| 7 | `move_tiles` | Every arrow and drag works: the whole game | `match`, reusing a function by turning |
| 8 | `can_move` | The game ends when nothing can move | Reasoning, `\|\|` |
| 9 | `highest_tile` | The way to 1024 lights up, and 1024 wins | Finding the biggest number |
| 10 | `undo` | Undo takes back the last move | `Option`, `take`, owned values |
