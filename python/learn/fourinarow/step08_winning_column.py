"""
Step 8: look one disc ahead

Return a column where `disc` would get four in a row right away, or None
if there is none:

    0 1 2 3 4 5 6
    . . . . . . .
    . . . . . . .
    . . . . . . .       winning_column(board, 'red') is 0
    . . R . . . .       winning_column(board, 'yellow') is 1
    . . Y Y Y . .
    . R R R Y . .

Yellow can't win in column 5: a disc there falls to the bottom row.

Try each column with room: drop `disc` there and ask winner about the new
board. You wrote all the functions you need already.

The computer on Medium asks this twice: first where it can win, and then
where you can win, so that it can block you there. Right now it never finds
a column, so Medium plays at random.
"""

from games.fourinarow.model import Board, Disc
from learn.fourinarow.step02_drop_disc import drop_disc
from learn.fourinarow.step04_valid_columns import valid_columns
from learn.fourinarow.step06_winner import winner


def winning_column(board: Board, disc: Disc) -> int | None:
    # TODO: replace this line.
    return None
