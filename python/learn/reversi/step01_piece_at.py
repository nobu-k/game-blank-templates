"""
Step 1: look at a square

The board is a list of 8 rows, from the top down. Each row is a list of 8
squares, from left to right. A square holds 'yellow', 'purple', or None
while it's empty. Here is the board a game starts with, with Y for
'yellow' and P for 'purple':

             col 0 1 2 3 4 5 6 7
    row 0        . . . . . . . .
    row 1        . . . . . . . .
    row 2        . . . . . . . .
    row 3        . . . P Y . . .
    row 4        . . . Y P . . .
    row 5        . . . . . . . .
    row 6        . . . . . . . .
    row 7        . . . . . . . .

So board[3] is row 3, and board[3][4] is the square in column 4 of that
row. It holds 'yellow'. The row comes first!

A cell such as Cell(col=4, row=3) names a square: cell.col is its column
and cell.row its row.

Return what the square at `cell` holds: 'yellow', 'purple' or None.
Watch out: later steps ask about cells off the board too, such as
Cell(col=8, row=3) or Cell(col=2, row=-1). Return None for those, and
don't crash. Python makes this tricky: board[8] crashes with an
IndexError, but board[-1] doesn't. It's the last row! So check that the
row and the column are on the board before you look.

The board on the screen asks this function about each square. Right now it
always returns None, so the board looks empty.
"""

from games.reversi.model import Board, Cell, Square


def piece_at(board: Board, cell: Cell) -> Square:
    # TODO: replace this line.
    return None
