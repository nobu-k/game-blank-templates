# Snake, step by step

`cargo run -p snake-learn`, then open the files in `src/` in order.

Snake is the first game here that moves by itself: the game moves the snake
one cell at a time, and your functions decide where it goes.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `next_cell` | The snake sets off, but leaves a trail | `match`, making structs |
| 2 | `move_snake` | It slithers along without a trail | Slices, `extend_from_slice` |
| 3 | `turn` | The arrow keys steer it, but never straight back | `match` as a lookup table |
| 4 | `hits_wall` | Running into a wall ends the game | Conditions with `\|\|` |
| 5 | `same_cell` | The snake eats the apple and scores a point | Comparing structs, `&&` |
| 6 | `random_free_cell` | Apples pop up anywhere the snake isn't | Loops in loops, `get` (the hard one) |
| 7 | `move_or_grow` | Each apple makes the snake longer | Combining your own functions |
| 8 | `hits_itself` | Biting your own body ends the game | `any`, leaving out the head |
| 9 | `speed_for` | The longer the snake, the faster it goes | `as f64`, `min` |
