"""Words for squares and lines, for the text under the board."""

from __future__ import annotations

from games.tictactoe.model import Line

SQUARE_NAMES = [
    "top left",
    "top middle",
    "top right",
    "middle left",
    "center",
    "middle right",
    "bottom left",
    "bottom middle",
    "bottom right",
]


def square_name(square: int) -> str:
    """Such as "top left" for square 0."""
    return SQUARE_NAMES[square] if 0 <= square < len(SQUARE_NAMES) else f"square {square + 1}"


def line_name(line: Line) -> str:
    """Such as "across the top row" for (0, 1, 2)."""
    a, b, _ = line
    if b - a == 1:
        return f"across the {['top', 'middle', 'bottom'][a // 3]} row"
    if b - a == 3:
        return f"down the {['left', 'middle', 'right'][a]} column"
    return f"diagonally from the top {'left' if a == 0 else 'right'}"
