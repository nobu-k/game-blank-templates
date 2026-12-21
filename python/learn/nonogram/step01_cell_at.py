"""
Step 1: read a square

A nonogram is a grid of squares. You fill some of them in, and if you fill
the right ones, a picture appears. The game keeps your marks in `grid`, a
list of rows from top to bottom. Each row is a list of marks from left to
right, and each mark is one of three words:

    'empty'     nothing there yet
    'filled'    a filled square
    'crossed'   crossed out: you're sure it stays empty

                col 0      col 1      col 2
    row 0    [ 'filled',  'empty',   'crossed' ],
    row 1    [ 'empty',   'filled',  'filled'  ],
    row 2    [ 'empty',   'empty',   'filled'  ],

So grid[1] is row 1, and grid[1][2] is the mark in row 1, column 2: here
it's 'filled'.

Return the mark at `cell`. Its row is cell.row and its column cell.col.

The board also asks about squares just past the edge of the grid, to see
whether a filled square has filled neighbors to join up with. There is no
square there, so return 'empty'. Careful: grid[5] raises an IndexError, and
grid[-1] is even sneakier: it doesn't fail at all, but gives you the last
row. So make sure the row is from 0 up to len(grid) - 1 before you look it
up, and the column too.

Right now this always returns 'empty', so the game draws every square as
empty, whatever you click.
"""

from games.nonogram.model import Cell, Grid, Mark


def cell_at(grid: Grid, cell: Cell) -> Mark:
    # TODO: replace this line.
    return "empty"
