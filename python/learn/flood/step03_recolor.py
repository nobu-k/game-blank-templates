"""
Step 3: paint the region

Picking a color paints every square of your region in that color. Return a
new board on which each cell in cells has the color color. Every other
square keeps its color:

    board      cells                      result
    0 0 1      Cell(col=0, row=0)         3 3 1
    2 0 1      Cell(col=1, row=0)  --->   2 3 1
    2 2 1      Cell(col=1, row=1)         2 2 1
               color: 3

Make a new board, and leave board itself unchanged: Restart goes back to
the board the game started with.

Right now this returns the board as it is, so picking a color does nothing.

One way to do it: copy every row with [list(squares) for squares in board].
Then go through the cells with for col, row in cells: and change the copy.
"""

from games.flood.model import Board, Cell


def recolor(board: Board, cells: list[Cell], color: int) -> Board:
    # TODO: replace this line.
    return board
