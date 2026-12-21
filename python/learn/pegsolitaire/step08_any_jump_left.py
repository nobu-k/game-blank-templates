"""
Step 8: is the game over?

The game ends when no peg can jump any more. Return True if any peg on the
board still has a jump, and False if none has. Right now this always says
True, so the game never ends.

Go through every cell of the grid, with a loop over the rows and another one
over the columns inside it. As soon as jumps_from finds a jump for a cell,
return True: no need to look any further. If the loops finish without
finding one, return False.

You don't have to check for a peg first: for an empty hole or a corner,
jumps_from finds nothing.
"""

from games.pegsolitaire.model import Board, Cell
from learn.pegsolitaire.step06_jumps_from import jumps_from


def any_jump_left(board: Board) -> bool:
    # TODO: replace this line.
    return True
