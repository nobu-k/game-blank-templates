"""
Step 6: notice the win

Return True when every light is off, and False while any light is on.
On True the game shows that you won and remembers your fewest presses.

Right now this always says False: you can switch every light off and
nothing happens.

The function you wrote in the step before does most of the work.
"""

from games.lightsout.model import Board
from learn.lightsout.step05_count_lit import count_lit


def is_solved(board: Board) -> bool:
    # TODO: replace this line.
    return False
