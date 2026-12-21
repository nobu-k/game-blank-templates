"""
Step 5: look all around

A new disc can trap lines in all eight directions at once. A yellow disc
on + here flips all eight P's around it:

    Y . Y . Y
    . P P P .
    Y P + P Y
    . P P P .
    Y . Y . Y

The eight directions are in the tuple DIRECTIONS, imported below. Return
the discs that flips_in_direction finds in each of them, all together in
one list.

Right now this looks only to the right, so only lines to the right of a
new disc flip.
"""

from games.reversi.model import DIRECTIONS, Board, Cell, Direction, Player
from learn.reversi.step04_flips_in_direction import flips_in_direction


def flips_for(board: Board, cell: Cell, player: Player) -> list[Cell]:
    # TODO: look in all eight directions, not only to the right.
    return flips_in_direction(board, cell, Direction(col=1, row=0), player)
