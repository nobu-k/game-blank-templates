# Tic-Tac-Toe, step by step

`cargo run -p tictactoe-learn`, then open the files in `src/` in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `place_mark` | Clicked squares get an X | Arrays, `Option`, `let mut` |
| 2 | `next_mark` | X and O take turns | Loops, counting, `==` |
| 3 | `empty_squares` | The computer plays, on a random free square | Ranges, `Vec`, `push` |
| 4 | `three_in_a_row` | Three in a row lights up | Comparing, `&&` |
| 5 | `winner` | The game ends with a winner and keeps a tally | Searching, returning early |
| 6 | `is_full` | Draws end the game too | Reusing your own functions |
| 7 | `winning_move` | Medium takes its wins and blocks yours | Trying moves on copies |
| 8 | `minimax` | Hard never loses | Recursion (the hard one) |
