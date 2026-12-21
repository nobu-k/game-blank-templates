"""Boards as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.fourinarow.model import COLS, ROWS, Board

DISCS = {"R": "red", "Y": "yellow"}
LETTERS = {"red": "R", "yellow": "Y"}


def board_from(drawing: str) -> Board:
    """Builds a board from a drawing that looks like the screen, such as
    ". Y . . . . . / R R . . . . .": the top row first, R for red, Y for
    yellow and . for an empty space. Rows left out at the top are empty."""
    lines = [line.replace(" ", "") for line in drawing.replace("/", "\n").splitlines()]
    rows = [[DISCS.get(char) for char in line] for line in lines if line.strip()]
    return [[None] * COLS for _ in range(ROWS - len(rows))] + rows


def draw(board) -> str:
    """Draws a board the way board_from reads it, one row per line."""
    if not isinstance(board, (list, tuple)):
        return repr(board)
    lines = []
    for row in board:
        if not isinstance(row, (list, tuple)):
            lines.append(repr(row))
            continue
        lines.append(" ".join("." if disc is None else LETTERS.get(disc, repr(disc)) for disc in row))
    return "\n".join(lines) or "an empty list"
