"""
Step 8: the arrow keys

An arrow key slides the tile next to the gap that way. The left arrow takes
the tile right of the gap and slides it left:

     5  1  3  4               5  1  3  4
     2  .  7  8     left      2  7  .  8
     9  6 10 12   ------->    9  6 10 12
    13 14 11 15              13 14 11 15

`direction` is the way the arrow points, as a step in rows and columns:

    left   Direction(row=0, col=-1)      up     Direction(row=-1, col=0)
    right  Direction(row=0, col=1)       down   Direction(row=1, col=0)

Return the index of the tile that slides: start at the gap and go one step
the other way. If that's off the board there is no such tile, so return None.

Right now this always returns None, so the arrow keys do nothing.
"""

from games.fifteen.model import Direction, Tiles
from learn.fifteen.step01_cell_of import cell_of
from learn.fifteen.step02_find_gap import find_gap


def tile_for_arrow(tiles: Tiles, direction: Direction, size: int) -> int | None:
    # TODO: replace this line.
    return None
