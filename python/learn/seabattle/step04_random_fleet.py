"""
Step 4: hide a fleet at random

Right now every fleet is the same: five ships stacked in the top left
corner. The computer hides its fleet there in every game, and the Random
button gives you that one too.

Return a new fleet with a ship for each length in FLEET (5, 4, 3, 3 and 2),
in that order. Put each ship at a random place where it fits on the grid
and doesn't touch the ships before it.

One way to do it:

  1. Make an empty list for the fleet: fleet = []
  2. For each length in FLEET:
       a. Make an empty list for the places it could go: options = []
       b. Loop over every row and every column, both in range(SIZE), and
          over both DIRECTIONS, 'across' and 'down'. For each, make the
          ship Ship(Cell(col, row), length, direction) and get its
          squares. If they fit on the grid and don't touch fleet, append
          the ship to options.
       c. Pick one of the options at random, and append it to fleet.
  3. Return fleet.

Get random numbers from random(). Each call gives a number from 0 up to,
but not including, 1, as random.random() does in other programs. Here,
random is the parameter: use it, and nothing else, so the checks can give
it the numbers they want.

Why not put a ship anywhere and try again when it doesn't fit? That could
take many tries. A ship picked from the options always fits.
"""

import random
from typing import Callable

from games.seabattle.model import DIRECTIONS, FLEET, SIZE, Cell, Ship
from learn.seabattle.step01_ship_cells import ship_cells
from learn.seabattle.step02_fits_on_grid import fits_on_grid
from learn.seabattle.step03_touches_fleet import touches_fleet


def random_fleet(random: Callable[[], float] = random.random) -> list[Ship]:
    # TODO: replace all of this.
    return [Ship(Cell(0, index * 2), length, "across") for index, length in enumerate(FLEET)]
