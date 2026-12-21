"""
Step 6: notice a draw

When every square has a mark and nobody has three in a row, the game is a
draw. The game already knows about winners. Now it needs to know when the
board is full.

Return True if no square is empty any more, and False if one is.

Right now the board is never full, so a game without a winner never ends.
"""

from games.tictactoe.model import Board
from learn.tictactoe.step03_empty_squares import empty_squares


def is_full(board: Board) -> bool:
    # TODO: replace this line.
    return False
