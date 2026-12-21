"""Your Nonogram functions. In learning mode the game runs on these."""

from learn.nonogram.step01_cell_at import cell_at
from learn.nonogram.step02_next_mark import next_mark
from learn.nonogram.step03_row_of import row_of
from learn.nonogram.step04_column_of import column_of
from learn.nonogram.step05_runs_of import runs_of
from learn.nonogram.step06_line_done import line_done
from learn.nonogram.step07_is_solved import is_solved
from learn.nonogram.step08_paint_line import paint_line
from learn.nonogram.step09_random_picture import random_picture

__all__ = [
    "cell_at",
    "next_mark",
    "row_of",
    "column_of",
    "runs_of",
    "line_done",
    "is_solved",
    "paint_line",
    "random_picture",
]
