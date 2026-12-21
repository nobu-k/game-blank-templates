"""
Step 6: find the winner

Look for four in a row anywhere on the board. Every line of four starts at
some cell and runs in one of four directions. They're in the tuple
DIRECTIONS, which is already imported below:

    Cell(col=1, row=0)      across, to the right
    Cell(col=0, row=1)      down
    Cell(col=1, row=1)      diagonally down to the right
    Cell(col=1, row=-1)     diagonally up to the right

The other four directions find the same lines, from their other end.

Go through every cell, row by row. An empty cell starts no line, so skip
it. For a cell with a disc, try every direction. As soon as line_of_four
finds four cells, return who has them and where, as a Win like this:

    Win(disc='red', cells=[the four cells])

If nobody has four in a row, return None. ROWS is 6 and COLS is 7.

Right now there's never a winner, so the game goes on after four in a row.
"""

from games.fourinarow.model import COLS, DIRECTIONS, ROWS, Board, Cell, Win
from learn.fourinarow.step05_line_of_four import line_of_four


def winner(board: Board) -> Win | None:
    # TODO: replace this line.
    return None
