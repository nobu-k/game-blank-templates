"""
Step 4: find the columns with room

Return a list of the columns that aren't full yet, from left to right. A
column is full when its top space, in row 0, has a disc. For this board:

    0 1 2 3 4 5 6
    R . . Y . . .
    Y . . R . . .
    R . . Y . . .        valid_columns(board) is [1, 2, 4, 5, 6]
    Y . . R . . .
    R . . Y . . .
    Y . R R . . .

When you play against the computer, it picks one of these columns. Right
now the list is always empty, so the computer can't find a column.
"""

from games.fourinarow.model import COLS, Board


def valid_columns(board: Board) -> list[int]:
    # TODO: replace this line.
    return []
