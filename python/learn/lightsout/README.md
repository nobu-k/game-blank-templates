# Lights Out, step by step

`python learn.py lightsout`, then open the files in this folder in order.
This is the easiest game here: a good one to start with.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `is_lit` | The lights come on | Lists in lists |
| 2 | `flip` | A press switches the light you press | List comprehensions, making a new list |
| 3 | `neighbors_of` | The lights a press will switch get a ring | Coordinates |
| 4 | `press` | A press switches a whole plus of lights | Loops, using your own functions |
| 5 | `count_lit` | The Lights on counter works | Adding up |
| 6 | `is_solved` | You can win, and Best keeps your fewest presses | `True` and `False` |
| 7 | `random_puzzle` | Every new game is a different puzzle | Random numbers, repeating |
| 8 | `chase_hint` | The Hint button shows you what to press | Loops in loops (the hard one) |

Good to talk about afterwards: the order of presses never matters, and
pressing a light twice is the same as not pressing it. That's why a puzzle
made by pressing random lights can always be solved.
