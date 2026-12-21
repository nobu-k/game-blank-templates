"""
Step 8: notice a win

You win when every square without a mine is revealed. Return True if that
is so, and False if there's still a safe square to reveal.

Flags don't matter: you can win without planting a single one.

Right now this always returns False, so the game never ends with a win.
"""

from games.minesweeper.model import Board


def is_won(board: Board) -> bool:
    # TODO: replace this line.
    return False
