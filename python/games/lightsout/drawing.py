"""Boards as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.lightsout.model import Board, Cell


def board_from(drawing: str) -> Board:
    """Builds a board from a drawing that looks like the screen: the top row
    first, # a light that is on and . one that is off."""
    return [[light == "#" for light in line.split()] for line in drawing.strip().splitlines()]


def draw(board: Board, marked: list[Cell] | tuple[Cell, ...] = ()) -> str:
    """Draws a board the way board_from reads it, with x on the marked cells."""
    spots = {(col, row) for col, row in marked}
    return "\n".join(
        " ".join("x" if (col, row) in spots else "#" if lit else "." for col, lit in enumerate(lights))
        for row, lights in enumerate(board)
    )
