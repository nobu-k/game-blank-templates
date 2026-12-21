"""
Step 7: solve the puzzle

The puzzle is solved when every row and every column is done. clues.rows is
a list of the clues of the rows, from the top, and clues.columns a list of
the clues of the columns, from the left. Each clue is a list of numbers,
such as [2, 1].

Return True if every row of `grid` is done with its clue, and every column
too. If one line isn't done, return False. Your row_of, column_of and
line_done do most of the work.

Don't compare the grid with the hidden picture! Some clues fit more than
one picture, and then any of them counts. Random puzzles can be like that.

Right now this always returns False, so the game never ends.
"""

from games.nonogram.model import Clues, Grid
from learn.nonogram.step03_row_of import row_of
from learn.nonogram.step04_column_of import column_of
from learn.nonogram.step06_line_done import line_done


def is_solved(grid: Grid, clues: Clues) -> bool:
    # TODO: replace this line.
    return False
