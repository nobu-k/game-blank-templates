"""
Step 6: check a line

A line is done when the runs of its filled squares are exactly the numbers
of its clue, in the same order:

    line          its runs    clue       done?

    # # . # .     2 1         2 1        yes
    # . # # .     1 2         2 1        no: the order is wrong
    # # # x #     3 1         3          no: one run too many
    # . . . .     1           1 1        no: one run too few
    . x . x       (none)      (none)     yes

Return True if runs_of(line) holds the same numbers as `clue`, in the same
order, and False if it doesn't.

Good news: in Python, == compares two lists number by number, in order. So
[2, 1] == [2, 1] is True, and [2, 1] == [1, 2] is False.

Right now this always returns False, so the numbers never turn grey.
"""

from games.nonogram.model import Clue, Line
from learn.nonogram.step05_runs_of import runs_of


def line_done(line: Line, clue: Clue) -> bool:
    # TODO: replace this line.
    return False
