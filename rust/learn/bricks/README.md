# Bricks, step by step

`cargo run -p bricks-learn`, then open the files in `src/` in order.

Like Snake, Bricks moves by itself: many times a second, the game moves the
ball on a little, and your functions decide where it goes, what it bounces off
and what it breaks.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `paddle_x` | The paddle stops at the walls | `min` and `max` on `f64` |
| 2 | `move_ball` | The ball flies off, and away for good | Structs, `..ball`, speed × time |
| 3 | `bounce_off_walls` | It bounces off the walls and the top | `if`, `abs` |
| 4 | `ball_lost` | A missed ball costs a life, and three end the game | Comparing numbers |
| 5 | `overlaps` | The paddle bounces the ball back up | Conditions with `&&` |
| 6 | `bounce_off_paddle` | Where the ball lands on the paddle aims it | Angles, `sin` and `cos` (the hard one) |
| 7 | `hit_brick` | Bricks break, but the ball ploughs on through | Searching a slice, `Option<usize>` |
| 8 | `bounce_off_brick` | The ball bounces off the bricks it breaks | Finding the least of four |
| 9 | `brick_points` | Each brick scores, the higher the more | Turning a table into a formula |
| 10 | `build_wall` | The whole wall of five rows stands there | Loops in loops, `as f64` |
| 11 | `speed_for` | Each new level has a faster ball | Turning a formula into code |

The game moves the ball in many small steps each frame, so a fast ball can't
jump over a brick: see `advance` in `games/bricks/src/state.rs` once the
steps are done.
