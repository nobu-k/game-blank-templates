"""
Step 2: drop a disc

Return a new board with `disc` in column `col`, in the row where it lands.
lowest_empty_row from step 1 tells you which row that is. If the column is
full, return `board` as it is.

Leave `board` itself unchanged. Later on, the computer tries out moves on
copies of the board, and the real board must stay as it is. Careful:
list(board) copies the list of rows, but not the rows in it. The copy and
`board` would share the same rows, so a disc put into one shows up in the
other too. Copy every row.

In the game, the columns are numbered 1 to 7, so the key 1 drops a disc
into column 0.

Right now this returns `board` as it is, so clicking a column does nothing.
"""

from games.fourinarow.model import Board, Disc
from learn.fourinarow.step01_lowest_empty_row import lowest_empty_row


def drop_disc(board: Board, col: int, disc: Disc) -> Board:
    # TODO: replace this line.
    return board
