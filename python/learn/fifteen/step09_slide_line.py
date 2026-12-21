"""
Step 9: slide a whole line

A click on a tile in the gap's row or column slides that tile and every
tile between it and the gap, all at once:

     5  1  3  4               5  1  3  4
     2  .  7  8    click 8    2  7  8  .
     9  6 10 12   -------->   9  6 10 12
    13 14 11 15              13 14 11 15

Right now only a tile next to the gap moves. A line is like pressing an
arrow key a few times, and you know how to do that:

  1. Get the cells of the gap and of the tile at `index` with `cell_of`.
  2. If they're in neither the same row nor the same column, nothing moves:
     return tiles.
  3. The tiles move towards the gap. This is the direction:
       Direction(row=max(-1, min(1, gap.row - tile.row)),
                 col=max(-1, min(1, gap.col - tile.col)))
     max(-1, min(1, x)) keeps x between -1 and 1: it's -1 if x is
     negative, 1 if it's positive and 0 if it's 0.
  4. Count how many tiles move: the number of steps from the gap to the
     tile.
  5. That many times, slide the tile that `tile_for_arrow` picks for that
     direction.
  6. Return the result.
"""

from games.fifteen.model import Direction, Tiles
from learn.fifteen.step01_cell_of import cell_of
from learn.fifteen.step02_find_gap import find_gap
from learn.fifteen.step03_slide import slide
from learn.fifteen.step04_can_slide import can_slide
from learn.fifteen.step08_tile_for_arrow import tile_for_arrow


def slide_line(tiles: Tiles, index: int, size: int) -> Tiles:
    # TODO: replace this line.
    return slide(tiles, index) if can_slide(tiles, index, size) else tiles
