"""
Step 9: win the battle

Return True if every ship of fleet is sunk by shots, and False if any ship
is still afloat.

Right now this always says False, so the battle never ends. Even with the
whole enemy fleet at the bottom of the sea, you can keep on firing.
"""

from games.seabattle.model import Cell, Ship
from learn.seabattle.step07_is_sunk import is_sunk
from learn.seabattle.step08_ships_left import ships_left


def fleet_sunk(fleet: list[Ship], shots: list[Cell]) -> bool:
    # TODO: replace this line.
    return False
