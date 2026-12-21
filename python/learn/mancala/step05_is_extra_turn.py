"""
Step 5: go again

When your last stone lands in your own store, you sow again. `last` is
where `player`'s last stone landed. Return True if that's `player`'s
store, and False otherwise.

Right now this always says False, so the turn always passes.
"""

from games.mancala.model import Player
from learn.mancala.step02_store_of import store_of


def is_extra_turn(last: int, player: Player) -> bool:
    # TODO: replace this line.
    return False
