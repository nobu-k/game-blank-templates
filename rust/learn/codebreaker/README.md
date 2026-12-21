# Code Breaker, step by step

`cargo run -p codebreaker-learn`, then open the files in `src/` in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `add_peg` | Picking a color puts a peg in the row, four at most | Conditions, ownership, `push` |
| 2 | `remove_peg` | Backspace takes the last peg back | `pop` |
| 3 | `is_complete` | A full row can be checked, and the next row opens | Slices, comparing lengths |
| 4 | `random_code` | Every game hides a new code instead of four reds | Loops, random whole numbers, `as usize` |
| 5 | `exact_matches` | Dots show the pegs in the right place | Comparing two slices place by place |
| 6 | `color_counts` | Rings show right colors in the wrong place, too many | Counting with a Vec of counters |
| 7 | `answer` | Repeated colors are counted right | Putting your functions together (the hard one) |
| 8 | `is_solved` | Cracking the code wins, and the best game is remembered | Structs |
| 9 | `all_codes` | The Possible number shows all 1,296 codes | Loops inside loops, `clone` |
| 10 | `still_possible` | The Possible number drops with every answer | Iterators, `all` |

The hidden code is four reds until step 4, and Give up shows it, so steps 1
to 4 can be tried without knowing anything about the answers yet. Until
step 7, the answer gives a ring to every peg whose color is anywhere in the
code: guessing four pegs of one color shows the mistake. The Possible number
(steps 9 and 10) is off unless you choose Show under the board.
