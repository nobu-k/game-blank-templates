"""Boards as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.checkers.model import Board, Piece

SQUARES = {
    "y": Piece("yellow", False),
    "Y": Piece("yellow", True),
    "b": Piece("blue", False),
    "B": Piece("blue", True),
}

#: Some cells, drawn on the board with one character instead of their piece.
Marks = list[tuple[str, list]]


def board_from(drawing: str) -> Board:
    """Builds a board from a drawing that looks like the screen: the top row
    first, y for a yellow piece, b for a blue one, capitals for kings, and .
    for an empty square."""
    return [[SQUARES.get(char) for char in line.split()] for line in drawing.strip().splitlines()]


def copy_board(board: Board) -> Board:
    """A copy of a board, with new rows, so a check can't spoil the original."""
    return [list(squares) for squares in board]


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


def char_for(square) -> str:
    """The character for what a square holds: ? for anything but a piece or None."""
    if square is None:
        return "."
    if isinstance(square, tuple) and len(square) == 2:
        player, is_king = square
        char = {"yellow": "y", "blue": "b"}.get(player, "?") if isinstance(player, str) else "?"
        return char.upper() if is_king is True else char
    return "?"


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
        lines.append(" ".join(_mark_at(marks, col, row) or char_for(square) for col, square in enumerate(squares)))
    return "\n".join(lines)


def _part(move, index: int):
    """Part index of a move (0 from_, 1 to, 2 captured), or None if move isn't one."""
    if isinstance(move, tuple) and len(move) == 3:
        return move[index]
    return None


def move_marks(moves) -> Marks:
    """The cells the moves come from, go to and take, for drawing with marks."""
    if not isinstance(moves, (list, tuple)):
        return []

    def every(index: int) -> list:
        return [cell for cell in (_part(move, index) for move in moves) if cell is not None]

    return [("+", every(0)), ("*", every(1)), ("x", every(2))]
