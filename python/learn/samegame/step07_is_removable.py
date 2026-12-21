"""
Step 7: protect single tiles

In SameGame you can only remove a group of two or more tiles. Right now a
single tile is enough, which makes the game far too easy.

Return True if the group may be removed and False if not.
"""

from games.samegame.model import Tile


def is_removable(group: list[Tile]) -> bool:
    # TODO: change this line.
    return len(group) >= 1
