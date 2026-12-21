"""
Step 6: put the food somewhere new

This picks where food appears: at the start, and each time the snake eats.
Right now that's always the same cell. Return a random cell instead, but
never one the snake is on.

One way to do it:

  1. Make an empty list: free = []
  2. Loop over the rows: for row in range(ROWS). Inside that loop, loop over
     the columns: for col in range(COLS). That visits every cell, row by
     row, the way you read a page.
  3. For each Cell(col, row), find out with same_cell whether a part of the
     snake is on it. If none is, append the cell to free.
  4. Return a random cell from the list:
     free[int(random() * len(free))]

Go row by row: the checks pass in a `random` that always gives the same
number, so they expect one particular cell.

If the snake ever fills the whole board, free is empty and there is nothing
to pick: free[0] would crash. Return None then. That's right: there's no room
left, and you win.
"""

import random

from games.snake.model import COLS, ROWS, Cell, Snake
from learn.snake.step05_same_cell import same_cell


def random_free_cell(snake: Snake, random=random.random) -> Cell | None:
    # TODO: replace this line.
    return Cell(14, 7)
