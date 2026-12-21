"""
Step 5: add up the points

This moves the whole board to the left: every row slides, then merges.
Each call to merge_row gives points too, but this throws them away, so
Score stays at 0.

Add up the points of all the rows, and return them with the new board, as
a Moved(board, points):

    2 2 . .             4 . . .
    4 . 4 .    --->     8 . . .     points: 4 + 8 = 12
    . . . 2             2 . . .
    8 4 2 .             8 4 2 .

You'll need a for loop over the rows instead of the list comprehension, so
that you can keep the points of each row as you go.
"""

from games.doubles.model import Board, Moved
from learn.doubles.step03_slide_row import slide_row
from learn.doubles.step04_merge_row import merge_row


def move_left(board: Board) -> Moved:
    # TODO: add up the points.
    return Moved([merge_row(slide_row(row)).row for row in board], 0)
