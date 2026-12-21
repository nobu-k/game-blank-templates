"""Your Sudoku functions. In learning mode the game runs on these."""

from learn.sudoku.step01_row_of import row_of
from learn.sudoku.step02_col_of import col_of
from learn.sudoku.step03_box_of import box_of
from learn.sudoku.step04_set_value import set_value
from learn.sudoku.step05_toggle_mark import toggle_mark
from learn.sudoku.step06_peers import peers
from learn.sudoku.step07_conflicts import conflicts
from learn.sudoku.step08_candidates import candidates
from learn.sudoku.step09_single_candidate import single_candidate
from learn.sudoku.step10_is_solved import is_solved
from learn.sudoku.step11_solve import solve

__all__ = [
    "row_of",
    "col_of",
    "box_of",
    "set_value",
    "toggle_mark",
    "peers",
    "conflicts",
    "candidates",
    "single_candidate",
    "is_solved",
    "solve",
]
