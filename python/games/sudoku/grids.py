"""Grids as text, for the puzzles, the tests and the learner's checks."""

from __future__ import annotations

from typing import Callable

from games.sudoku.model import Grid


def grid_from(text: str) -> Grid:
    """Reads a grid from text: 81 digits and dots (for empty cells) row by row,
    from the top left. Spaces, line breaks and the lines of a drawing such as
    draw makes are skipped."""
    return [0 if char == "." else int(char) for char in text if char in ".0123456789"]


def show_digit(digit: int, cell: int) -> str:
    return "." if digit == 0 else str(digit)


def draw(grid: Grid, show: Callable[[int, int], str] = show_digit) -> str:
    """Draws a grid with lines between the boxes, and a dot for an empty cell.
    show picks what to write in each cell instead of its digit."""
    rows = []
    for row in range(9):
        if row in (3, 6):
            rows.append("------+-------+------")
        cells = [show(grid[row * 9 + col] if row * 9 + col < len(grid) else 0, row * 9 + col) for col in range(9)]
        rows.append(" | ".join(" ".join(cells[start : start + 3]) for start in (0, 3, 6)))
    return "\n".join(rows)
