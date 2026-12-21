"""
Step 3: hide the mines

The mines go down when you reveal your first square, so the game can keep
that one safe. Return a list of count different cells for the mines, on a
board of size × size squares, picked at random. None of them may be on
safe_cell or next to it, so the first square always opens an area to start
from.

Think of drawing names from a hat:

  1. Make a list, free, of every cell that may get a mine: go through every
     row and column, and leave out the cells on or next to safe_cell. A cell
     is next to it when its column and its row are both at most 1 away, as
     in abs(col - safe_cell.col) <= 1.
  2. Make an empty list, mines.
  3. While mines has fewer than count cells: pick a random cell from free,
     add it to mines and take it out of free, so it can't be picked again.
  4. Return mines.

Get random numbers from random(). Each call gives a number from 0 up to,
but not including, 1, as random.random() does in other programs. Here,
random is the parameter: use it, and nothing else, so the checks can give
it the numbers they want.

Right now there are no mines at all.
"""

import random
from typing import Callable

from games.minesweeper.model import Cell


def place_mines(size: int, count: int, safe_cell: Cell, random: Callable[[], float] = random.random) -> list[Cell]:
    # TODO: replace this line.
    return []
