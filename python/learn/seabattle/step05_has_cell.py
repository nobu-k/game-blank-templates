"""
Step 5: find a square in a list

Return True if cells has a cell with the same column and row as cell, and
False if not.

In some languages that takes care, because two things that look the same
can count as different. Not here: a Cell is a NamedTuple, and Python
compares those by what's in them, so Cell(4, 5) == Cell(4, 5) is True.
That's why Python's in works for cells: cell in cells is True when one of
cells is == cell.

The game keeps a list of the squares each side fired at, and asks this
function whether a square is in it. Right now the answer is always no, so
you can waste shots on squares you fired at before, and the computer fires
at A1 over and over again.
"""

from games.seabattle.model import Cell


def has_cell(cells: list[Cell], cell: Cell) -> bool:
    # TODO: replace this line.
    return False
