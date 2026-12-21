"""
Step 2: find the neighbors

Your region starts in the top-left corner and grows into the squares next
to it: left, right, above and below. On a board of 4 × 4 squares, the
neighbors of Cell(col=1, row=2) are:

               (1, 1)
        (0, 2)   *    (2, 2)
               (1, 3)

Return a list of the neighbors that are on the board, as Cells. Columns and
rows go from 0 to size - 1, so a square on an edge has three neighbors, and
one in a corner has two. The order doesn't matter.

The white line on the board goes around your region. Right now it goes
around the corner square alone: without neighbors, the region can't take in
the squares next to it, even when they have the corner's color.
"""

from games.flood.model import Cell


def neighbors_of(cell: Cell, size: int) -> list[Cell]:
    col, row = cell
    # TODO: replace this line.
    return []
