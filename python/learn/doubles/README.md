# Doubles, step by step

`python learn.py doubles`, then open the files in this folder in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `empty_cells` | Two 2s appear on the empty board | A loop in a loop, lists of cells |
| 2 | `add_random_tile` | New tiles land on random squares, sometimes a 4 | Random choices, copying a board |
| 3 | `slide_row` | The arrows slide the tiles (all of them to the left) | List comprehensions, filling up a list |
| 4 | `merge_row` | Equal tiles merge into one worth double | Looking at neighbors in a list |
| 5 | `move_left` | Score and Best count the merges | Adding up as you go |
| 6 | `rotate` | → works: the board turns, moves left and turns back | Rows and columns, `reversed` |
| 7 | `move` | Every arrow and drag works: the whole game | Reusing a function by turning |
| 8 | `can_move` | The game ends when nothing can move | Reasoning, `or` |
| 9 | `highest_tile` | The way to 1024 lights up, and 1024 wins | Finding the biggest number |
| 10 | `undo` | Undo takes back the last move | State without changing it |
