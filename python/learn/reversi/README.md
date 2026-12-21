# Reversi, step by step

`python learn.py reversi`, then open the files in this folder in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `piece_at` | The four discs in the middle appear | Lists in lists, checking bounds |
| 2 | `next_cell` | The arrow keys move a cursor over the board | NamedTuples, coordinates |
| 3 | `place_discs` | Clicks put discs on the board | Copying a list of lists |
| 4 | `flips_in_direction` | Discs flip, in lines to the right of the new one | Loops that stop early (the hard one) |
| 5 | `flips_for` | Discs flip in all eight directions | Looping over a tuple of directions |
| 6 | `legal_moves` | Only real moves are marked and allowed | Combining conditions with `and` |
| 7 | `count_discs` | The disc counts at the top work | Counting with a dict |
| 8 | `next_player` | Players pass, and the game ends with a winner | Deciding in order |
| 9 | `most_flips` | Medium flips as many discs as it can | Finding the best in a list |
| 10 | `square_value` | Hard grabs the corners | Conditions with `and` and `or` |
