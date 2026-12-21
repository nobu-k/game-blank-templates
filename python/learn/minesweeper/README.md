# Minesweeper, step by step

`python learn.py minesweeper`, then open the files in this folder in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `reveal` | Clicked squares open | Lists in lists, `replace` |
| 2 | `neighbors_of` | Open squares count their neighbors: 8, 5 or 3 | Loops in loops, edges |
| 3 | `place_mines` | Mines hide under the squares, never under the first | Random picks without repeats |
| 4 | `count_mines_around` | The numbers count mines | Counting with a condition, your own functions |
| 5 | `reveal_area` | Empty areas open all at once | Recursion (the hard one) |
| 6 | `toggle_flag` | Right-click plants a flag, and takes it away | `not`, the same trick as step 1 |
| 7 | `mines_left` | The Mines counter goes down as you flag | Counting |
| 8 | `is_won` | You can win, and your best time is kept | `all`, or stopping early |
| 9 | `reveal_mines` | Losing shows where all the mines were | List comprehensions with a condition |
| 10 | `chord` | Clicking a number clears around it | Putting it all together |
