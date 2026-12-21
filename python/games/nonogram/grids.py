"""Grids as text, for the pictures, the tests and the learner's checks."""

from __future__ import annotations

from games.nonogram.model import Grid, Line

MARKS = {"#": "filled", "x": "crossed", ".": "empty"}
SYMBOLS = {"filled": "#", "crossed": "x", "empty": "."}

#: What the symbols in a drawing mean.
KEY = "# filled  . empty\nx crossed out"


def grid_from(drawing: str) -> Grid:
    """Reads a grid from a drawing that looks like the screen: one line of
    text per row, top row first, with # for a filled square, x for a crossed
    out one and . for an empty one. Spaces don't matter."""
    return [[MARKS.get(symbol, "empty") for symbol in "".join(text.split())] for text in drawing.strip().splitlines()]


def line_from(drawing: str) -> Line:
    """One line of squares from a drawing such as "# # . x"."""
    return grid_from(drawing)[0]


def draw_line(line) -> str:
    """Draws a line the way line_from reads it, with ? for what isn't a mark."""
    return " ".join(SYMBOLS.get(mark, "?") if isinstance(mark, str) else "?" for mark in line)


def draw(grid: Grid) -> str:
    """Draws a grid the way grid_from reads it."""
    return "\n".join(draw_line(line) for line in grid)
