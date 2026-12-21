"""
Step 6: find the jumps

A piece can jump over a piece of the other player that stands right next
to it, in one of its directions, onto the empty square just beyond. The
piece it jumps over is captured. Here the yellow piece on + can jump up and
to the right, over the b, onto *:

             col 0 1 2 3
    row 0        . . . *
    row 1        . . b .
    row 2        . + . .

A jump is a move whose captured is the cell of the piece it jumps over:

    Move(from_=Cell(col=1, row=2), to=Cell(col=3, row=0),
         captured=Cell(col=2, row=1))

Return the jumps of the piece at `cell`. It works much like
simple_moves, with two cells in each direction: over, one step away, and
to, two steps away. There is a jump when:

  - a piece of the other player stands on over, and
  - to is a dark square, and nothing stands on it.

In the checks, + marks where jumps start, * where they end, and x the
pieces they capture.

Right now this always returns an empty list, so no piece can jump.
"""

from games.checkers.model import Board, Cell, Move
from learn.checkers.step01_is_dark_square import is_dark_square
from learn.checkers.step03_piece_at import piece_at
from learn.checkers.step04_forward_directions import forward_directions


def jumps_from(board: Board, cell: Cell) -> list[Move]:
    # TODO: replace this line.
    return []
