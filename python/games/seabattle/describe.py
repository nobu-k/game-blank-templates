"""Words for squares and ships, for the text under the grids."""

from __future__ import annotations

from games.seabattle.model import FLEET, SHIP_NAMES

COLUMN_NAMES = "ABCDEFGHIJ"


def cell_name(cell) -> str:
    """Such as "C4" for Cell(col=2, row=3): the column's letter, then the row."""
    col, row = cell
    letter = COLUMN_NAMES[col] if 0 <= col < len(COLUMN_NAMES) else "?"
    return f"{letter}{row + 1}"


def ship_name(index: int) -> str:
    """The name of the ship at this place in a fleet, such as "carrier"."""
    return SHIP_NAMES[index] if 0 <= index < len(SHIP_NAMES) else "ship"


def name_of(fleet, ship) -> str:
    """The name of a ship in its fleet."""
    return ship_name(list(fleet).index(ship)) if ship in fleet else "ship"


def ship_with_length(index: int) -> str:
    """Such as "carrier (5 squares)"."""
    return f"{ship_name(index)} ({FLEET[index]} squares)"
