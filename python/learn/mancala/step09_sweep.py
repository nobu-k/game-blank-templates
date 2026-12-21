"""
Step 9: sweep up

When the game is over, each player puts the stones left in their own
pits into their own store. Return the board after that: every pit is
empty, and each store has the stones of its player's pits added to it.

PLAYERS is ('green', 'purple'), so `for player in PLAYERS:` runs your
code for both. Work on a copy, and leave `board` itself as it is.

Right now this returns `board` as it is: when the game ends, the stones
left in the pits stay there and count for nobody.
"""

from games.mancala.model import PLAYERS, Board
from learn.mancala.step01_pits_of import pits_of
from learn.mancala.step02_store_of import store_of


def sweep(board: Board) -> Board:
    # TODO: replace this line.
    return board
