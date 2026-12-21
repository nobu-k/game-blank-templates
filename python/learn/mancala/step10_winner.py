"""
Step 10: who won?

Return the player with more stones in their store: 'green' or 'purple'.
If both stores hold as many, it's a draw: return None.

Right now this always returns None, so every game ends in a draw.
"""

from games.mancala.model import Board, Player
from learn.mancala.step02_store_of import store_of


def winner(board: Board) -> Player | None:
    # TODO: replace this line.
    return None
