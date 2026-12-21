"""
Step 7: sink a ship

A ship sinks once every one of its squares has been hit. shots lists the
squares fired at so far, in any order, misses too. Return True if every
square of ship is in it, and False if not.

Right now ships never sink, however often you hit them.
"""

from games.seabattle.model import Cell, Ship
from learn.seabattle.step01_ship_cells import ship_cells
from learn.seabattle.step05_has_cell import has_cell


def is_sunk(ship: Ship, shots: list[Cell]) -> bool:
    # TODO: replace this line.
    return False
