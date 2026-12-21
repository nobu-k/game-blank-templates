"""
Step 8: close the gaps

When a column loses its last tile, an empty column stays behind:

    1 . 2             1 2
    0 . 1     --->    0 1

Return a new board without the empty columns. As in step 3, nothing has to
be moved: a column's position is its place in the list.
"""

from games.samegame.model import Board


def close_gaps(board: Board) -> Board:
    # TODO: replace this line.
    return board
