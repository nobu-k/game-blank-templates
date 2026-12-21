"""
Step 2: is there a peg?

The board is a list of rows from top to bottom, and each row is a list of
holes from left to right, True where a hole has a peg in it:

    board = [
        [False, False, True, True,  True, False, False],    row 0
        ...
        [True,  True,  True, False, True, True,  True ],    row 3
        ...
    ]

So board[3][2] is the peg left of the center: Cell(col=2, row=3). The
corners have no holes, and are always False.

Return whether there is a peg at cell. The game draws every peg through this
function. Right now it says there is none, so the board looks empty.

Watch out: col and row can be anything, even -1 or 99, and asking about them
must not crash. There's no peg out there. And in Python, board[-1] is the last
row, not "nothing", so check that row and col are inside the board before you
use them.
"""

from games.pegsolitaire.model import Board, Cell


def peg_at(board: Board, cell: Cell) -> bool:
    col, row = cell
    # TODO: replace this line.
    return False
