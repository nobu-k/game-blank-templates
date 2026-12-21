"""
Step 6: hit something

Return the ship of fleet that covers cell, or None if that square is open
water. Your ship_cells and has_cell can tell whether a ship covers it.

Right now there is never a ship anywhere, so every shot is a miss: yours,
and the computer's too.
"""

from games.seabattle.model import Cell, Ship
from learn.seabattle.step01_ship_cells import ship_cells
from learn.seabattle.step05_has_cell import has_cell


def ship_at(fleet: list[Ship], cell: Cell) -> Ship | None:
    # TODO: replace this line.
    return None
