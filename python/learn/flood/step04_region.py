"""
Step 4: flood the region

This is the heart of the game, and the biggest step. Take your time!

Your region is the top-left square, together with every square you can
reach from it by stepping to a neighbor of the same color, again and again:

    0 0 1 2          # # . .
    1 0 0 2          . # # .
    1 1 0 2   --->   . . # .        (# is in the region)
    2 0 0 0          . # # #

Right now this returns the corner and its neighbors of the same color, but
not their neighbors, and so on. So the region never gets further than one
step from the corner.

Return a list of every cell in the region, each of them once. One way:

  1. Remember the corner's color: color = color_at(board, CORNER)
  2. Make an empty list for the region: cells = []
  3. Inside this function, write another one, visit(cell):
       - If the square at cell has another color, stop: return.
       - If cells has this cell already, stop too.
       - Put the cell in cells.
       - Call visit for each of the cell's neighbors.
  4. Call visit(CORNER), then return cells.

A function that calls itself is called recursive. What would happen if it
didn't check whether cells has the cell already?
"""

from games.flood.model import CORNER, Board, Cell
from learn.flood.step01_color_at import color_at
from learn.flood.step02_neighbors_of import neighbors_of


def region(board: Board) -> list[Cell]:
    # TODO: replace all of this.
    color = color_at(board, CORNER)
    same_color = [cell for cell in neighbors_of(CORNER, len(board)) if color_at(board, cell) == color]
    return [CORNER, *same_color]
