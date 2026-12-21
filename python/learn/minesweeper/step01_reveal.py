"""
Step 1: reveal a square

The board is a list of rows from top to bottom, and each row is a list of
squares from left to right:

             col 0  1  2
      row 0      A  B  C        board = [[A, B, C],
      row 1      D  E  F                 [D, E, F]]

So the square at Cell(col=2, row=1) is board[1][2], which is F. Every
square is a Square like this one:

    Square(is_mine=False, is_revealed=False, is_flagged=False)

Return a new board in which the square at cell is revealed, and every other
square is the same as before. A square with a flag stays covered: that's
what the flag is for.

Don't change board or its squares. Make a new board, row by row, and a new
square for the one that changes: replace(square, is_revealed=True) is a
copy of square with one thing changed. (A square can't be changed anyway:
square.is_revealed = True stops with a FrozenInstanceError.)

Right now this returns the board as it is, so clicking does nothing.
"""

from dataclasses import replace

from games.minesweeper.model import Board, Cell


def reveal(board: Board, cell: Cell) -> Board:
    # TODO: replace this line.
    return board
