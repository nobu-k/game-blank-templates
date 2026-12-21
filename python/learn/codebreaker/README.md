# Code Breaker, step by step

`python learn.py codebreaker`, then open the files in this folder in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `add_peg` | Picking a color puts a peg in the row, four at most | Conditions, making a new list |
| 2 | `remove_peg` | Backspace takes the last peg back | Slices |
| 3 | `is_complete` | A full row can be checked, and the next row opens | Comparing lengths |
| 4 | `random_code` | Every game hides a new code instead of four reds | Loops, `append`, random whole numbers |
| 5 | `exact_matches` | Dots show the pegs in the right place | Comparing two lists place by place |
| 6 | `color_counts` | Rings show right colors in the wrong place, too many | Counting with a list of counters |
| 7 | `answer` | Repeated colors are counted right | Putting your functions together (the hard one) |
| 8 | `is_solved` | Cracking the code wins, and the best game is remembered | Objects with named fields |
| 9 | `all_codes` | The Possible number shows all 1,296 codes | Loops inside loops |
| 10 | `still_possible` | The Possible number drops with every answer | List comprehensions, `all` |

The hidden code is four reds until step 4, and Give up shows it, so steps 1
to 4 can be tried without knowing anything about the answers yet. Until
step 7, the answer gives a ring to every peg whose color is anywhere in the
code: guessing four pegs of one color shows the mistake. The Possible number
(steps 9 and 10) is off unless you choose Show under the board.
