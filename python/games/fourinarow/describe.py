"""Words for lines of four, for the text under the board."""

from __future__ import annotations

from games.fourinarow.model import ROWS, Cell

ROW_NAMES = [
    "the bottom row",
    "the second row",
    "the third row",
    "the fourth row",
    "the fifth row",
    "the top row",
]


def line_name(cells: list[Cell]) -> str:
    """Such as "across the bottom row" for four cells in row 5."""
    if len(cells) < 2:
        return "in a row"
    first, second = Cell(*cells[0]), Cell(*cells[1])
    if first.row == second.row:
        index = ROWS - 1 - first.row
        return f"across {ROW_NAMES[index] if 0 <= index < len(ROW_NAMES) else 'a row'}"
    if first.col == second.col:
        return f"stacked in column {first.col + 1}"
    rises = (second.col - first.col) * (second.row - first.row) < 0
    return f"diagonally, {'up' if rises else 'down'} to the right"
