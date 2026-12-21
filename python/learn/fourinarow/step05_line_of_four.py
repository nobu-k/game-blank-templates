"""
Step 5: spot four in a row

Four in a row can run across, down or diagonally. To check one, start at a
cell and take three steps in a direction. A direction says how far one step
goes: Cell(col=1, row=0) is one column to the right, Cell(col=0, row=1) one
row down, and Cell(col=1, row=-1) diagonally up to the right.

       0 1 2 3 4 5 6
    0  . . . . . . .
    1  . . . . . . .     From start Cell(col=0, row=5) in direction
    2  . . . R . . .     Cell(col=1, row=-1), the cells are
    3  . . R Y . . .     Cell(col=0, row=5), Cell(col=1, row=4),
    4  . R Y Y . . .     Cell(col=2, row=3) and Cell(col=3, row=2).
    5  R Y Y R . . .     They all hold 'red', so return those four.

A cell has a col and a row: start.col and start.row, and Cell(col, row)
makes a new one.

If the four cells all hold the same disc, return them in a list, from
`start` on. If they don't, return an empty list. Watch out for two things:

  - Four empty spaces are all the same too (None), but they aren't four
    in a row.
  - The line can run off the board. Below the bottom row, board[6] raises
    an IndexError. Above the top row it's worse: board[-1] doesn't fail,
    because in Python it's the last row, the bottom one. So make sure that
    0 <= row < ROWS and 0 <= col < COLS before you look at a cell.

The game asks this about every cell and direction, and lights up the cells
it gets back. Right now the list is always empty, so nothing lights up.
"""

from games.fourinarow.model import COLS, ROWS, Board, Cell, Direction


def line_of_four(board: Board, start: Cell, direction: Direction) -> list[Cell]:
    # TODO: replace this line.
    return []
