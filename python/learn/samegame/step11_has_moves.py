"""
Step 11: notice the end of the game

Return True if there is still a group to remove somewhere on the board, and
False if there is none. On False the game ends and shows the result.

There is a group as soon as any tile has a matching neighbor, and you
already have a function that finds those.
"""

from games.samegame.model import Board, Cell
from learn.samegame.step05_matching_neighbors import matching_neighbors


def has_moves(board: Board) -> bool:
    # TODO: replace this line.
    return True
