"""Boards as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.pegsolitaire.model import SIZE, Board, Cell


def is_hole(col: int, row: int) -> bool:
    """The holes of the board, worked out here rather than with game.py,
    which a learner may not have finished."""
    return 2 <= col <= 4 or 2 <= row <= 4


def board_from(drawing: str) -> Board:
    """Builds a board from a drawing that looks like the screen: the top row
    comes first, o is a peg and . an empty hole, two characters per column.
    The corners stay blank. The drawing may be indented."""
    lines = [line for line in drawing.split("\n") if line.strip()]
    indent = min(len(line) - len(line.lstrip()) for line in lines)

    def peg(col: int, row: int) -> bool:
        line = lines[row] if row < len(lines) else ""
        at = indent + col * 2
        return at < len(line) and line[at] == "o" and is_hole(col, row)

    return [[peg(col, row) for col in range(SIZE)] for row in range(SIZE)]


def draw(board: Board, marked: list[Cell] | tuple[Cell, ...] = ()) -> str:
    """Draws a board the way board_from reads it, with x on the marked cells."""
    spots = {(col, row) for col, row in marked}

    def mark(col: int, row: int, peg: bool) -> str:
        if (col, row) in spots:
            return "x"
        if not is_hole(col, row):
            return " "
        return "o" if peg else "."

    return "\n".join(" ".join(mark(col, row, peg) for col, peg in enumerate(pegs)).rstrip() for row, pegs in enumerate(board))


def draw_with_numbers(board: Board) -> str:
    """draw with the column numbers above and the row numbers beside it."""
    top = "   " + " ".join(str(col) for col in range(len(board[0]) if board else SIZE))
    rows = [f"{row}  {line}".rstrip() for row, line in enumerate(draw(board).split("\n"))]
    return "\n".join([top, *rows])
