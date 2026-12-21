# Peg Solitaire, step by step

`python learn.py pegsolitaire`, then open the files in this folder in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `is_on_board` | The square board becomes a cross | `and` and `or` |
| 2 | `peg_at` | The pegs appear | Lists in lists, staying inside them |
| 3 | `middle_of` | The peg a jump would take gets a cross | Coordinates, whole-number division |
| 4 | `can_jump` | Pegs move only by real jumps | Putting rules together (the hard one) |
| 5 | `jump` | The peg you jump over comes off the board | Copying before changing |
| 6 | `jumps_from` | The holes a peg can jump to light up | List comprehensions, using your own functions |
| 7 | `pegs_left` | The Pegs counter works | Adding up |
| 8 | `any_jump_left` | The game ends and remembers your best | Loops in loops, stopping early |
| 9 | `rating_for` | A finished game gets a rating | `if` after `if` |
| 10 | `undo` | Undo takes jumps back, all the way | New lists instead of changed ones |

Good to talk about afterwards: every jump takes exactly one peg, so a game
that ends with one peg always takes 31 jumps. What changes is which jumps,
and in which order.
