"""
Step 3: keep pieces in the well

Before every move, the game asks this function whether the piece could be
on the cells it would move to. Return True if every one of `cells` is
inside the well and empty, and False if even one isn't.

The well is a list of 20 rows, top row first, and each row is a list of 10
squares. `well[row][col]` is None for an empty square, or the letter of the
shape whose block landed there, such as 'T'.

A cell is inside the well if its col is from 0 to COLS - 1 and its row from
0 to ROWS - 1. Check that before you look in the well: well[20] raises an
IndexError. And watch out: well[5][-1] doesn't fail, it quietly gives you
the last square of row 5, so a cell left of the wall would look empty.

Right now this only checks the floor, so pieces slide out through the
walls.
"""

from games.blocks.model import COLS, ROWS, Cell, Well


def fits(well: Well, cells: list[Cell]) -> bool:
    # TODO: check the walls, the top and the squares of the well too.
    return all(cell.row < ROWS for cell in cells)
