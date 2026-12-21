"""
Step 3: look at a square

Return what the square at `cell` holds: a piece, or None. The row comes
first: the square at Cell(col=3, row=5) is board[5][3].

Watch out: later steps ask about cells off the board too, such as
Cell(col=8, row=3) or Cell(col=2, row=-1). Return None for those, and
don't crash. Python makes this tricky: board[8] crashes with an
IndexError, but board[-1] doesn't. It's the last row! So check that the
row and the column are on the board before you look.

The board draws its pieces by itself, but the rules of the game ask this
function what stands on a square. Right now it says that every square is
empty, so you can't pick up a piece.
"""

from games.checkers.model import Board, Cell, Square


def piece_at(board: Board, cell: Cell) -> Square:
    # TODO: replace this line.
    return None
