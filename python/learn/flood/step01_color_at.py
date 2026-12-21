"""
Step 1: read the color of a square

The board is a list of rows from top to bottom, and each row is a list of
colors from left to right. Colors are numbers: 0 is red, 1 yellow, 2 blue,
3 green, 4 purple and 5 white.

           col 0  1  2
    row 0      0  0  4        board = [[0, 0, 4],
    row 1      2  0  1                 [2, 0, 1],
    row 2      3  5  1                 [3, 5, 1]]

So board[1] is the middle row, and board[1][2] is the last square in that
row: Cell(col=2, row=1), which is yellow.

Return the color of the square at cell. The game draws every square in the
color this function gives it. Right now it says 0 for every square, so the
whole board is red.
"""

from games.flood.model import Board, Cell


def color_at(board: Board, cell: Cell) -> int:
    col, row = cell
    # TODO: replace this line.
    return 0
