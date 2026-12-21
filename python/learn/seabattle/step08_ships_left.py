"""
Step 8: count the ships afloat

Return how many ships of fleet are not sunk yet by shots.

Right now this counts every ship, sunk or not, so the counters at the top
never go down.
"""

from games.seabattle.model import Cell, Ship
from learn.seabattle.step07_is_sunk import is_sunk


def ships_left(fleet: list[Ship], shots: list[Cell]) -> int:
    # TODO: replace this line.
    return len(fleet)
