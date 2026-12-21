"""
Step 10: clear around a number

Say a square shows 2, and you have flagged two of its neighbors. Then its
other neighbors must be safe. Clicking the number reveals them all at once:

    . . . .                     0 0 0 0
    . 1 . .        --->         0 1 1 1
    . . F .                     0 1 F .
    . . . .                     0 1 . .

              chord(board, Cell(col=1, row=1))

Return the board with every neighbor of cell revealed, the way reveal_area
reveals them, but only if:

  - the square at cell is revealed, and
  - the number of flags among its neighbors is the same as its number.

Otherwise return board as it is. If a flag is wrong, a mine gets revealed,
and the game is lost. That's the risk!
"""

from games.minesweeper.model import Board, Cell
from learn.minesweeper.step02_neighbors_of import neighbors_of
from learn.minesweeper.step04_count_mines_around import count_mines_around
from learn.minesweeper.step05_reveal_area import reveal_area


def chord(board: Board, cell: Cell) -> Board:
    # TODO: replace this line.
    return board
