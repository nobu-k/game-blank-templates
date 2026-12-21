# Nonogram, step by step

`cargo run -p nonogram-learn`, then open the files in `src/` in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `cell_at` | Clicked squares fill in, and touching ones join up | `Vec` in a `Vec`, `get`, `as usize` |
| 2 | `next_mark` | Clicks go round: filled, crossed out, empty | `match` on an enum |
| 3 | `row_of` | Numbers appear beside the rows | Indexing, `clone` |
| 4 | `column_of` | ... and above the columns | Loops and `push`, or `map` and `collect` |
| 5 | `runs_of` | The numbers become real clues: 2 1, not 3 | Loops, counting (the hard one) |
| 6 | `line_done` | Numbers turn grey once their line matches | Comparing a `Vec` with a slice |
| 7 | `is_solved` | The picture appears, and the best time is kept | `enumerate`, putting functions together |
| 8 | `paint_line` | Dragging marks a whole line | `abs`, `min` and `max`, ranges |
| 9 | `random_picture` | Random puzzles, as many as you like | Closures, a `Vec` of `Vec`s |
