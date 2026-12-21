# Dots and Boxes, step by step

`cargo run -p dotsandboxes-learn`, then open the files in `src/` in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `nearest_line` | The line you point at lights up, and a click draws it | `round`, `floor`, `abs`, `as i32` |
| 2 | `all_lines` | Guides show every line, and the computer answers yours | Loops inside loops, `..` and `..=` |
| 3 | `is_drawn` | Every line can be drawn only once | `contains`, comparing structs |
| 4 | `sides_drawn` | Boxes with three sides light up | Arrays of structs, counting |
| 5 | `boxes_of` | Pointing at a line shows your mark in the boxes beside it | Staying on the board |
| 6 | `completed_by` | That mark shows only where the line completes a box | Reusing your own functions |
| 7 | `draw_line` | Completed boxes are yours, and you draw again | Owning and changing a value, `as usize` |
| 8 | `scores` | The numbers at the top count the boxes | Loops over a Vec of Vecs, counting |
| 9 | `is_over` | The game ends and says who won | Comparing lengths |
| 10 | `safe_lines` | Medium stops handing you boxes | `all`, combining tests |
| 11 | `choose_line` | Medium takes every box you leave open | Choosing between Vecs |
