"""
Step 1: is this light on?

The board is a list of rows from top to bottom, and each row is a list of
lights from left to right. A light is True when it is on:

           col 0  1  2
    row 0      #  .  .        board = [[True,  False, False],
    row 1      #  .  #                 [True,  False, True ],
    row 2      .  .  .                 [False, False, False]]

So board[1] is the middle row, and board[1][2] is the last light in that
row: Cell(col=2, row=1).

Return whether the light at the given column and row is on. The game reads
every light through this function. Right now it says that every light is
off, so the whole board stays dark.
"""

from games.lightsout.model import Board, Cell


def is_lit(board: Board, cell: Cell) -> bool:
    col, row = cell
    # TODO: replace this line.
    return False
