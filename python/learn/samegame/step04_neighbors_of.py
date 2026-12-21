"""
Step 4: find the neighbors

Return a list of the four cells around this one: left, right, below and
above. The neighbors of Cell(col=2, row=3) are:

                Cell(2, 4)
    Cell(1, 3)      *      Cell(3, 3)
                Cell(2, 2)

The order doesn't matter. Some neighbors may be off the board, and that's
fine: your tile_at already says there is no tile there.
"""

from games.samegame.model import Cell


def neighbors_of(cell: Cell) -> list[Cell]:
    col, row = cell
    # TODO: replace this line.
    return []
