# Minesweeper, step by step

`cargo run -p minesweeper-learn`, then open the files in `src/` in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `reveal` | Clicked squares open | `Vec` in `Vec`, `let mut` |
| 2 | `neighbors_of` | Open squares count their neighbors: 8, 5 or 3 | Loops in loops, edges, `usize` |
| 3 | `place_mines` | Mines hide under the squares, never under the first | Random picks without repeats, `remove` |
| 4 | `count_mines_around` | The numbers count mines | Counting, your own functions |
| 5 | `reveal_area` | Empty areas open all at once | Recursion, ownership (the hard one) |
| 6 | `toggle_flag` | Right-click plants a flag, and takes it away | `!`, the same trick as step 1 |
| 7 | `mines_left` | The Mines counter goes down as you flag | Counting, `i32` and `as` |
| 8 | `is_won` | You can win, and your best time is kept | `all`, or returning early |
| 9 | `reveal_mines` | Losing shows where all the mines were | `&mut` loops |
| 10 | `chord` | Clicking a number clears around it | Putting it all together |
