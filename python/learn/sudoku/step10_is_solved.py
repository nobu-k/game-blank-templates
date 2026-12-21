"""
Step 10: notice a solved puzzle

Return True if every cell holds a digit and no digit clashes, and False
otherwise.

Right now this always returns False, so the game never ends: even when the
grid is full and nothing is red, the clock keeps running.
"""

from games.sudoku.model import Grid
from learn.sudoku.step07_conflicts import conflicts


def is_solved(grid: Grid) -> bool:
    # TODO: replace this line.
    return False
