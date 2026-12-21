"""
Step 4: spot three in a row

A line is a tuple of three square numbers, such as (0, 1, 2) for the top row
or (2, 4, 6) for a diagonal:

     0 | 1 | 2
    ---+---+---
     3 | 4 | 5
    ---+---+---
     6 | 7 | 8

Return True if all three squares of `line` hold the same mark, and False if
not. Watch out: three empty squares are the same too (None, None and None),
but they aren't three in a row.

Right now this is always False, so nothing lights up.
"""

from games.tictactoe.model import Board, Line


def three_in_a_row(board: Board, line: Line) -> bool:
    # TODO: replace this line.
    return False
