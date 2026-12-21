"""
Step 1: find the square next door

The maze is a grid of squares. Column 0 is on the left, and row 0 is at the
top, so rows count down the screen like lines of text. These are the
squares around Cell(col=3, row=2), as (col, row):

                 (3, 1)
                   up
    (2, 2) left    *    right (4, 2)
                  down
                 (3, 3)

Return the square next to cell in direction, which is 'up', 'right', 'down'
or 'left'. Don't worry about walls or the edges yet: a square outside the
maze is fine for now.

A Cell is a pair of numbers with names: cell.col and cell.row, and
Cell(4, 2) makes a new one.

Right now this returns the square it gets, so the arrow keys don't move you
at all.
"""

from games.maze.model import Cell


def neighbor(cell: Cell, direction: str) -> Cell:
    # TODO: replace this line.
    return cell
