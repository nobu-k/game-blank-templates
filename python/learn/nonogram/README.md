# Nonogram, step by step

`python learn.py nonogram`, then open the files in this folder in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `cell_at` | Clicked squares fill in, and touching ones join up | Lists in lists, checking bounds |
| 2 | `next_mark` | Clicks go round: filled, crossed out, empty | `if` and `return` |
| 3 | `row_of` | Numbers appear beside the rows | Reading a list from a list |
| 4 | `column_of` | ... and above the columns | List comprehensions |
| 5 | `runs_of` | The numbers become real clues: 2 1, not 3 | Loops, counting (the hard one) |
| 6 | `line_done` | Numbers turn grey once their line matches | Comparing lists |
| 7 | `is_solved` | The picture appears, and the best time is kept | `all`, putting functions together |
| 8 | `paint_line` | Dragging marks a whole line | `abs`, `min` and `max`, `range` |
| 9 | `random_picture` | Random puzzles, as many as you like | Random numbers, lists of lists |

Nobody has to write a solver: `games/nonogram/solver.py` works out a puzzle
line by line, the way people do. A test uses it to make sure every
hand-made picture has one answer that needs no guessing, and the game uses
it to skip random pictures that would need guessing.
