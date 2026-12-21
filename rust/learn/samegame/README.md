# SameGame, step by step

`cargo run -p samegame-learn`, then open the files in `src/` in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `random_color` | The all-red board gets its colors | Numbers and `as` |
| 2 | `tile_at` | The tile under the mouse lights up | `Option`, `get`, `?` |
| 3 | `remove_from_column` | Clicked tiles disappear and the ones above fall | Loops, `Vec`, `push` |
| 4 | `neighbors_of` | A plus lights up, and a click blasts it away | Structs, `vec!` |
| 5 | `matching_neighbors` | Only neighbors of the same color light up | `let else`, `if let` |
| 6 | `group_at` | Whole groups light up and disappear | Recursion, `&mut` (the hard one) |
| 7 | `is_removable` | Single tiles are safe | Conditions |
| 8 | `close_gaps` | Columns slide over to fill a gap | Ownership, `retain` |
| 9 | `count_tiles` | The Tiles counter works | Adding up |
| 10 | `group_score` | You score points | Unsigned numbers |
| 11 | `has_moves` | The game ends and remembers your best score | `enumerate`, returning early |
| 12 | `clamp_cell` | You can play with the keyboard | `clamp`, edge cases |
| 13 | `undo` | Undo brings the tiles back | Owned values, `pop` |
