"""
Step 9: deal a new board

Right now every game starts with the same board of diagonal stripes. Make a
random one instead: size rows of size squares, each with a random color from
0 up to, but not including, colors.

Call random() to get a random number. It works just like random.random()
from Python's random module: the number is at least 0 and always less than
1, such as 0.7316. Multiply it by colors and round down with int().

Fill the board row by row from the top, and each row from left to right, so
the checks get the same board as you.
"""

import random

from games.flood.model import Board


def random_board(size: int, colors: int, random=random.random) -> Board:
    # TODO: replace all of this.
    return [[(col + row) // 2 % colors for col in range(size)] for row in range(size)]
