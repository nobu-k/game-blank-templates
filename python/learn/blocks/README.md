# Falling Blocks, step by step

`python learn.py blocks`, then open the files in this folder in order.

Like Snake, this game moves by itself: the game lets the piece fall a row at
a time, and your functions decide where it can go, what happens when it
lands and how many points that's worth.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `move_piece` | A square falls, and the arrow keys move it | Copying a frozen dataclass with `replace` |
| 2 | `cells_of` | The pieces get their shapes | List comprehensions, from box to well |
| 3 | `fits` | The walls stop the pieces | Conditions in order, `all` |
| 4 | `lock_piece` | Pieces pile up, and the game ends at the top | Copying lists in lists |
| 5 | `drop_distance` | An outline shows where the piece lands; Space drops | `while` loops with a limit |
| 6 | `rotate` | Up and X turn the piece | Turning coordinates |
| 7 | `wall_kick` | Pieces turn next to a wall too | Trying options, returning early |
| 8 | `full_rows` | Full rows flash and count as Lines | Searching rows, `enumerate` |
| 9 | `clear_rows` | Full rows disappear and the rest moves down | Filtering, new rows (the hard one) |
| 10 | `score_for` | You score points, more for several rows at once | Turning a formula into code |
| 11 | `speed_for` | Every ten rows, the pieces fall faster | `min` |
| 12 | `next_from_bag` | The shapes come in random order, each once in seven | Random picks without repeats |

The game keeps everything in one `GameState` and moves it on with
`advance` in `games/blocks/state.py`, a function of the state and the
seconds that passed. It's worth a look once the steps are done.
