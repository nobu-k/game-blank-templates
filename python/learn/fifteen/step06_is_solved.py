"""
Step 6: notice when it's solved

The puzzle is solved when the tiles are in order: 1 at index 0, 2 at
index 1, and so on, with the gap last. Return True if they are.

Right now this always says False, so you could put every tile in its
place and nothing would happen. New game doesn't shuffle yet (that's the
next step), so the puzzle starts out solved: move a tile out of place and
back again to try it.
"""

from games.fifteen.model import Tiles


def is_solved(tiles: Tiles) -> bool:
    # TODO: replace this line.
    return False
