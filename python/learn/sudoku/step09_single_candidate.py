"""
Step 9: find a sure thing for the Hint button

When only one digit fits in an empty cell, that digit has to go there.
Return the first such cell, counting from 0, together with its digit, as a
Single such as Single(cell=2, digit=6). If no empty cell has exactly one
candidate, return None.

Watch out: a cell that already holds a digit often has just one candidate
too, its own digit. Skip those.

Right now this returns None, so Hint never finds anything.
"""

from games.sudoku.model import Grid, Single
from learn.sudoku.step08_candidates import candidates


def single_candidate(grid: Grid) -> Single | None:
    # TODO: replace this line.
    return None
