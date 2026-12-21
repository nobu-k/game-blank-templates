"""
Step 5: see where it lands

Space drops the piece straight down, and an outline shows where it will
land. Both need to know how far down the piece can go. Return how many rows
it can move down and still fit:

    . # # # .
    . . # . .
    . . . . .      Here the answer is 2. One row more,
    . . . . .      and the lowest # would be on a J.
    . J J J .

One way: start a counter at 0. As long as the piece moved down one row more
than the counter still fits, add 1 to the counter. Then return the counter.
Your move_piece, cells_of and fits do all the work.

A while loop that never stops freezes the game. To be safe, also stop when
the counter reaches ROWS: no piece can fall further than that.

Right now this returns 0, so Space locks the piece right where it is, in
mid-air.
"""

from games.blocks.model import ROWS, Piece, Well
from learn.blocks.step01_move_piece import move_piece
from learn.blocks.step02_cells_of import cells_of
from learn.blocks.step03_fits import fits


def drop_distance(well: Well, piece: Piece) -> int:
    # TODO: count how far the piece can fall.
    return 0
