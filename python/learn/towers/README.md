# Towers, step by step

`python learn.py towers`, then open the files in this folder in order. The
last big one is a solver that calls itself.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `start_pegs` | The tower stands on the left peg | Lists in lists, counting down |
| 2 | `top_disc` | Clicking a peg lifts its top disc | The last item of a list |
| 3 | `move` | Discs move from peg to peg, anywhere for now | New lists, `pop` and `append` |
| 4 | `can_move` | A disc only goes on a larger one, and arrows show where | Conditions, using your own functions |
| 5 | `is_solved` | You can win, and Best keeps your fewest moves | `True` and `False` |
| 6 | `fewest_moves` | Fewest shows the moves you need | Powers of two |
| 7 | `spare_of` | Watch moves the two smallest discs | A little arithmetic |
| 8 | `solve` | Watch moves the whole tower | Recursion (the hard one) |
| 9 | `rating` | The panel at the end rates your game | `if` statements in order |

Good to talk about afterwards: why `solve` always finds the fewest moves,
and why that number, `fewest_moves`, is twice the one for a disc fewer,
plus 1. Watch with 7 discs shows how the smallest disc moves every other turn.
