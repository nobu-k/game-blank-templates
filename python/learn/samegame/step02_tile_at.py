"""
Step 2: look up a tile

The board is a list of columns from left to right, and a column is a list of
tiles from bottom to top:

    row 1    D  .  F      board = [ [A, D],  [B],  [C, F] ]
    row 0    A  B  C
            col 0  1  2

So Cell(col=2, row=1) is F, which is board[2][1].

Return the tile at the given cell, or None if there is none.

Watch out: col and row can be anything, even -1 or 99, and that must not
crash. And in Python, board[-1] is the last column, not "nothing", so check
that col and row are inside the board before you use them.
"""

from games.samegame.model import Board, Cell, Tile


def tile_at(board: Board, cell: Cell) -> Tile | None:
    col, row = cell
    # TODO: replace this line.
    return None
