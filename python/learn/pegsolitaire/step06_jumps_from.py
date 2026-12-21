"""
Step 6: where can this peg go?

Return the holes the peg at cell can jump to. A peg only ever lands two
holes away, so there are four places to look at, marked x here:

             x
             o
         x o P o x
             o
             x

Make a list of those four cells, then keep the ones can_jump allows.

Right now this returns an empty list, so when you pick a peg, no hole
lights up.
"""

from games.pegsolitaire.model import Board, Cell
from learn.pegsolitaire.step04_can_jump import can_jump


def jumps_from(board: Board, cell: Cell) -> list[Cell]:
    col, row = cell
    # TODO: replace this line.
    return []
