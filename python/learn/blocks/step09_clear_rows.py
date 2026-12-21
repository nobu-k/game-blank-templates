"""
Step 9: clear full rows

This is the biggest step. Take your time!

Return the well without the rows whose numbers are in `rows`, with
everything above them moved down. The well has to keep its 20 rows, so put
as many new empty rows on top as you took out. Here `rows` is [17, 19]:

    row 16   . . . . . . . . . .               . . . . . . . . . .
    row 17   L L L I I I I T T T   clear_rows   . . . . . . . . . .
    row 18   L Z Z . O O J J J T      --->      . . . . . . . . . .
    row 19   S S T T T O O J Z Z               L Z Z . O O J J J T

One way to do it:

  1. Keep the rows that don't have to go:
     kept = [row for index, row in enumerate(well) if ...].
     `index in rows` tells you whether a row has to go.
  2. Make a list of empty rows, with a loop that runs once for every row
     that went: len(well) - len(kept) times. One empty row is
     [None] * COLS.
  3. Return the empty rows, then the kept ones: empty + kept.

Leave `well` itself as it is: make new lists, and don't remove rows from it.

Right now this returns the well as it was, so full rows flash but stay.
"""

from games.blocks.model import COLS, Well


def clear_rows(well: Well, rows: list[int]) -> Well:
    # TODO: take out the rows, and add empty ones on top.
    return well
