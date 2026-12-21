"""
Step 3: find the neighbors

A press switches a light and its four neighbors: the lights to its left
and right, above it and below it. Row 0 is the top row, so the neighbors
of Cell(col=2, row=1) are:

                (2, 0)
         (1, 1)   *    (3, 1)
                (2, 2)

Return a list of these four cells. The order doesn't matter. Some of them
may be off the board, and that's fine: your flip ignores those.

Right now this returns no neighbors at all. Move the mouse over the board:
only the light under it gets a ring.
"""

from games.lightsout.model import Cell


def neighbors_of(cell: Cell) -> list[Cell]:
    col, row = cell
    # TODO: replace this line.
    return []
