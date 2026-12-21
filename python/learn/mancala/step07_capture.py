"""
Step 7: capture

`board` is the board after `player` sowed, and `last` is where their
last stone landed. If `last` is one of their own pits, and it was empty
before, so it holds only that one stone now, they capture: that stone,
and all the stones in the pit across, go into their store.

  1. If `last` isn't one of pits_of(player), or doesn't hold exactly 1
     stone, return `board` as it is.
  2. Otherwise copy the board. In the copy, add the stones in `last` and
     in the pit across to the player's store, and set both pits to 0.
  3. Return the copy.

Leave `board` itself as it is.

Right now this returns `board` as it is, so nobody ever captures.
"""

from games.mancala.model import Board, Player
from learn.mancala.step01_pits_of import pits_of
from learn.mancala.step02_store_of import store_of
from learn.mancala.step06_opposite_pit import opposite_pit


def capture(board: Board, last: int, player: Player) -> Board:
    # TODO: capture the stones across.
    return board
