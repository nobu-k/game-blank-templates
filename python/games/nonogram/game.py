"""The logic of Nonogram as small functions, in the order in which the
exercises in learn/nonogram/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from typing import Callable

from games.nonogram.model import FILL_CHANCE, Cell, Clue, Clues, Grid, Line, Mark


def cell_at(grid: Grid, cell: Cell) -> Mark:
    """The mark at cell, or 'empty' for a cell off the grid."""
    col, row = cell
    if 0 <= row < len(grid) and 0 <= col < len(grid[row]):
        return grid[row][col]
    return "empty"


def next_mark(mark: Mark) -> Mark:
    """What a click makes of a mark: empty, filled, crossed out, empty again."""
    if mark == "empty":
        return "filled"
    if mark == "filled":
        return "crossed"
    return "empty"


def row_of(grid: Grid, row: int) -> Line:
    """The marks of one row, from left to right."""
    return grid[row]


def column_of(grid: Grid, col: int) -> Line:
    """The marks of one column, from top to bottom."""
    return [line[col] for line in grid]


def runs_of(line: Line) -> list[int]:
    """The lengths of the runs of filled squares in a line, in order."""
    runs = []
    run = 0
    for mark in line:
        if mark == "filled":
            run += 1
        elif run > 0:
            runs.append(run)
            run = 0
    if run > 0:
        runs.append(run)
    return runs


def line_done(line: Line, clue: Clue) -> bool:
    """Whether the filled squares of a line make exactly the runs of its clue."""
    return runs_of(line) == list(clue)


def is_solved(grid: Grid, clues: Clues) -> bool:
    """Whether every row and every column matches its clue."""
    return all(line_done(row_of(grid, row), clue) for row, clue in enumerate(clues.rows)) and all(
        line_done(column_of(grid, col), clue) for col, clue in enumerate(clues.columns)
    )


def paint_line(start: Cell, end: Cell) -> list[Cell]:
    """The cells of a straight line from start to end. It stays in the row of
    start if end is further sideways than up or down, and in its column if not."""
    if abs(end.col - start.col) >= abs(end.row - start.row):
        return [Cell(col, start.row) for col in range(min(start.col, end.col), max(start.col, end.col) + 1)]
    return [Cell(start.col, row) for row in range(min(start.row, end.row), max(start.row, end.row) + 1)]


def random_picture(size: int, random: Callable[[], float] = random.random) -> Grid:
    """A grid of random squares, each filled with a chance of FILL_CHANCE."""
    return [["filled" if random() < FILL_CHANCE else "empty" for _ in range(size)] for _ in range(size)]
