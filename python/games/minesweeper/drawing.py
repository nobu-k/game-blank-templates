"""Boards as text, for tests and for the learner's checks. Each square is one character."""

from __future__ import annotations

from games.minesweeper.model import Board, Cell, Square

KEY = "\n".join(
    [
        ".    covered square",
        "*    covered mine",
        "F    flag on a mine",
        "f    flag, but no mine under it",
        "0-8  revealed square, with its number",
        "X    revealed mine",
    ]
)

SQUARES = {
    ".": Square(),
    "*": Square(is_mine=True),
    "F": Square(is_mine=True, is_flagged=True),
    "f": Square(is_flagged=True),
    "X": Square(is_mine=True, is_revealed=True),
}
REVEALED = Square(is_revealed=True)


def board_from(drawing: str) -> Board:
    """Builds a board from a drawing that looks like the screen, in the
    characters of KEY. The number on a revealed square doesn't matter: any
    digit will do."""
    return [[SQUARES.get(char, REVEALED) for char in line.split()] for line in drawing.strip().splitlines()]


def mines_around(board: Board, cell: Cell) -> int:
    count = 0
    for row in range(cell.row - 1, cell.row + 2):
        for col in range(cell.col - 1, cell.col + 2):
            if (col, row) != (cell.col, cell.row) and 0 <= row < len(board) and 0 <= col < len(board[row]) and board[row][col].is_mine:
                count += 1
    return count


def draw_square(board: Board, square: Square, cell: Cell) -> str:
    if square.is_revealed:
        return "X" if square.is_mine else str(mines_around(board, cell))
    if square.is_flagged:
        return "F" if square.is_mine else "f"
    return "*" if square.is_mine else "."


def draw(board: Board) -> str:
    """Draws a board the way board_from reads it."""
    return "\n".join(" ".join(draw_square(board, square, Cell(col, row)) for col, square in enumerate(squares)) for row, squares in enumerate(board))


def draw_cells(size: int, cells: list[Cell]) -> str:
    """Draws only where the cells are, as *, on a board of size × size."""
    taken = {tuple(cell) for cell in cells}
    return "\n".join(" ".join("*" if (col, row) in taken else "." for col in range(size)) for row in range(size))
