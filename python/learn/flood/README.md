# Flood, step by step

`python learn.py flood`, then open the files in this folder in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `color_at` | The all-red board shows its colors | Lists in lists |
| 2 | `neighbors_of` | The region's outline takes in the corner's neighbors | Coordinates, list comprehensions |
| 3 | `recolor` | Picking a color paints the region | Copying before changing |
| 4 | `region` | The region floods across the board | Recursion (the hard one) |
| 5 | `is_one_color` | You can win, and Best keeps your fewest moves | `True` and `False`, nested loops |
| 6 | `moves_left` | The moves count down, and you can run out | Arithmetic |
| 7 | `region_size_after` | Pointing at a color tells you what it would do | Combining your own functions |
| 8 | `best_color` | The Hint button suggests a color | Finding the largest, ties |
| 9 | `random_board` | Every new game is a different board | Random numbers, building a grid |

Until step 9, every game is the same board of diagonal stripes. It is easy
to fill, so the win and the end of the moves can be tried early on.
