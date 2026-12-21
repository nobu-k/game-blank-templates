"""
Step 7: notice a draw

When all 42 spaces have a disc and nobody has four in a row, the game is a
draw. The game already knows about winners. Now it needs to know when the
board is full.

Return True if no column has room any more, and False if one has.

Right now the board is never full, so a game without a winner never ends.
"""

from games.fourinarow.model import Board
from learn.fourinarow.step04_valid_columns import valid_columns


def is_full(board: Board) -> bool:
    # TODO: replace this line.
    return False
