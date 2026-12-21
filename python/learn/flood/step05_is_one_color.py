"""
Step 5: notice the win

You win when the whole board has one color. Return True when every square
has the same color as the top-left one, and False as soon as one doesn't.

Right now this always says False: you can flood the whole board and nothing
happens.
"""

from games.flood.model import CORNER, Board
from learn.flood.step01_color_at import color_at
from learn.flood.step04_region import region


def is_one_color(board: Board) -> bool:
    # TODO: replace this line.
    return False
