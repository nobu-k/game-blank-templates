"""
Step 2: which way is that square?

You can also walk by clicking a square, as long as it's right next to you.
Then the game needs to know which way to go. Return the direction from start
to end:

                 (2, 1)
                  'up'
    (1, 2)        start        (3, 2)
    'left'       (2, 2)       'right'
                 (2, 3)
                 'down'

If end isn't one of those four squares, return None: it's further away, or
diagonal, or the same square.

DIRECTIONS is a tuple of the four: ('up', 'right', 'down', 'left'). Try each
with your neighbor from step 1, and see which one gets to end.

Right now this always returns None, so clicking does nothing.
"""

from games.maze.model import DIRECTIONS, Cell
from learn.maze.step01_neighbor import neighbor


def direction_to(start: Cell, end: Cell) -> str | None:
    # TODO: replace this line.
    return None
