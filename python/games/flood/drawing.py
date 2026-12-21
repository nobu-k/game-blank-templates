"""Boards as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.flood.model import Board

#: What the numbers in a drawing mean.
KEY = "0 red, 1 yellow, 2 blue,\n3 green, 4 purple, 5 white"


def board_from(drawing: str) -> Board:
    """Builds a board from a drawing that looks like the screen: the top row
    first, and each number a color."""
    return [[int(color) for color in line.split()] for line in drawing.strip().splitlines()]


def draw(board) -> str:
    """Draws a board the way board_from reads it."""
    return "\n".join(" ".join(str(color) for color in squares) for squares in board)


def draw_cells(size: int, cells) -> str:
    """A size × size grid with # on every cell in the list and . elsewhere."""
    marked = {tuple(cell) for cell in cells}
    return "\n".join(" ".join("#" if (col, row) in marked else "." for col in range(size)) for row in range(size))
