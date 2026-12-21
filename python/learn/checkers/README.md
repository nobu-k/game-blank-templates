# Checkers, step by step

`python learn.py checkers`, then open the files in this folder in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `is_dark_square` | The board turns into a checkerboard | Remainders with `%`, edges of the board |
| 2 | `start_board` | Twelve pieces each appear | Building a list of lists in loops |
| 3 | `piece_at` | You can pick up your pieces | Lists in lists, checking bounds |
| 4 | `forward_directions` | Arrows show which way a picked piece may go | NamedTuples, lists of directions |
| 5 | `simple_moves` | Pieces move, and the computer answers | Loops that build a list |
| 6 | `jumps_from` | Pieces jump over the other player's pieces | Combining conditions with `and` |
| 7 | `apply_move` | Jumped pieces come off, and kings are crowned | Changing a copy, not the original |
| 8 | `legal_moves` | When you can jump, you must | Keeping two lists apart |
| 9 | `winner` | The game ends when a player can't move | Using your own functions |
| 10 | `count_pieces` | The piece counts at the top work | Counting with a dict |
| 11 | `choose_move` | Medium looks one move ahead (the hard one) | Searching for the best, with ties |
