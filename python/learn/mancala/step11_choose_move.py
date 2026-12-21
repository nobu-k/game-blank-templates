"""
Step 11: play smart

This picks the pit that the computer sows on Medium. The code below picks
any pit with stones at random, as on Easy. Make it smarter:

  1. Find the pits whose last stone lands in the store, so that the
     computer goes again: `sow` tells you where the last stone lands, and
     `is_extra_turn` whether that gives another turn.
  2. Find the pits that capture: after sowing, `capture` puts more stones
     in the store than there were.
  3. Pick at random from the first list if it isn't empty, else from the
     second, else from all pits with stones.

`random()` gives a number from 0 up to, but not including, 1. So
`int(random() * len(pits))` is a random position in `pits`. When
`player` has no stones left, the lists are empty, and this returns None.
"""

import random

from games.mancala.model import Board, Player
from learn.mancala.step01_pits_of import pits_of
from learn.mancala.step02_store_of import store_of
from learn.mancala.step04_sow import sow
from learn.mancala.step05_is_extra_turn import is_extra_turn
from learn.mancala.step07_capture import capture


def choose_move(board: Board, player: Player, random=random.random) -> int | None:
    # TODO: go for another turn first, then for a capture.
    pits = [pit for pit in pits_of(player) if board[pit] > 0]
    if not pits:
        return None
    return pits[int(random() * len(pits))]
