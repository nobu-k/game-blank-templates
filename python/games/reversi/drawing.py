"""Boards as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.reversi.model import Board

SQUARES = {"Y": "yellow", "P": "purple"}
CHARS = {"yellow": "Y", "purple": "P"}

#: Some cells, drawn on the board with one character instead of their disc.
Marks = list[tuple[str, list]]


def board_from(drawing: str) -> Board:
    """Builds a board from a drawing that looks like the screen: the top row
    first, Y for a yellow disc, P for a purple one and . for an empty square."""
    return [[SQUARES.get(char) for char in line.split()] for line in drawing.strip().splitlines()]


def _spot(cell) -> tuple | None:
    """A cell as (col, row), or None if it isn't one."""
    try:
        col, row = cell
    except (TypeError, ValueError):
        return None
    return (col, row)


def _mark_at(marks: Marks, col: int, row: int) -> str | None:
    for char, cells in marks:
        if isinstance(cells, (list, tuple)) and any(_spot(cell) == (col, row) for cell in cells):
            return char
    return None


def draw(board, marks: Marks = ()) -> str:
    """Draws a board the way board_from reads it, one row per line. Copes with
    anything, since it also draws what learners' functions return."""
    if not isinstance(board, (list, tuple)):
        return repr(board)
    if len(board) == 0:
        return "an empty list"
    lines = []
    for row, squares in enumerate(board):
        if not isinstance(squares, (list, tuple)):
            lines.append(repr(squares))
            continue
        chars = []
        for col, square in enumerate(squares):
            mark = _mark_at(marks, col, row)
            if mark:
                chars.append(mark)
            elif square is None:
                chars.append(".")
            else:
                chars.append(CHARS.get(square, repr(square)) if isinstance(square, str) else repr(square))
        lines.append(" ".join(chars))
    return "\n".join(lines)
