"""Boards as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.tictactoe.model import Board


def board_from(drawing: str) -> Board:
    """Builds a board from a drawing that looks like the screen, such as
    "X O . / . X . / . . O": the top row first, . for an empty square.
    Spaces, slashes and line breaks are left out."""
    return [square if square in ("X", "O") else None for square in drawing if not square.isspace() and square != "/"]


def draw(board) -> str:
    """Draws a board the way board_from reads it, one row per line."""
    if not isinstance(board, (list, tuple)):
        return repr(board)
    rows = []
    for start in range(0, len(board), 3):
        rows.append(" ".join("." if square is None else str(square) for square in board[start : start + 3]))
    return "\n".join(rows) or "an empty list"
