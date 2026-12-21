"""Boards as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.doubles.model import Board


def board_from(drawing: str) -> Board:
    """Builds a board from a drawing that looks like the screen: the top row
    first, and . for an empty square."""
    return [[0 if each == "." else int(each) for each in line.split()] for line in drawing.strip().splitlines()]


def is_board(value) -> bool:
    """Whether value is a list of rows, as a board is."""
    return isinstance(value, (list, tuple)) and all(isinstance(row, (list, tuple)) for row in value)


def draw(board) -> str:
    """Draws a board the way board_from reads it, with the numbers lined up.
    Anything else is shown the way Python writes it."""
    if not is_board(board):
        return repr(board)
    texts = [["." if value == 0 else str(value) for value in row] for row in board]
    width = max([1, *(len(text) for row in texts for text in row)])
    return "\n".join(" ".join(text.rjust(width) for text in row) for row in texts)
