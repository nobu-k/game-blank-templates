"""
Step 5: find the simple moves

A move without a jump takes a piece one diagonal step, in one of its
directions, onto an empty dark square. A move looks like this:

    Move(from_=Cell(col=2, row=5), to=Cell(col=3, row=4), captured=None)

(The first part is called from_ because Python keeps the word from for
itself.) captured is for jumps, which come in the next step. Here it's
always None.

Return the moves of the piece at `cell`, or an empty list if there is no
piece. One way to do it:

  1. Look up the piece with piece_at. If it's None, return [].
  2. Make an empty list for the moves.
  3. For each direction in forward_directions(piece), work out the cell
     one step away: Cell(col=cell.col + direction.col, row=...).
  4. If that cell is a dark square and nothing stands on it, add a move
     to it to the list. Remember: is_dark_square says False off the
     board, but piece_at says None there, just as on an empty square.
  5. Return the list.

In the checks, + marks where moves start and * where they end.

Right now this always returns an empty list, so no piece can move.
"""

from games.checkers.model import Board, Cell, Move
from learn.checkers.step01_is_dark_square import is_dark_square
from learn.checkers.step03_piece_at import piece_at
from learn.checkers.step04_forward_directions import forward_directions


def simple_moves(board: Board, cell: Cell) -> list[Move]:
    # TODO: replace this line.
    return []
