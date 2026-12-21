"""
Step 10: let the computer aim at random

Right now the computer fires at the first square that isn't in shots, row
by row from the top left, starting with A1. Easy to see coming!

Make it pick a random square instead, out of all the squares that aren't
in shots. If every square is in shots, return None.

One way: loop over the grid as the code below does, but append every free
square to a list instead of returning the first one. Then return a random
square from that list.

On Hard, the computer only aims at every other square, like the dark
squares of a chessboard: even the shortest ship covers one of those. It
does that by adding the other squares to shots before it asks this
function.
"""

import random
from typing import Callable

from games.seabattle.model import SIZE, Cell
from learn.seabattle.step05_has_cell import has_cell


def computer_shot(shots: list[Cell], random: Callable[[], float] = random.random) -> Cell | None:
    # TODO: replace all of this.
    for row in range(SIZE):
        for col in range(SIZE):
            if not has_cell(shots, Cell(col, row)):
                return Cell(col, row)
    return None
