"""
Step 8: chase the lights down

Lights Out has a trick, called chasing the lights. Go through the rows from
the top. For every light that is on, press the light right below it: that
switches it off. Row by row, the lights move down, until only the bottom
row is lit, or none at all:

    # . .        . . .        . . .
    . . .  --->  # # .  --->  . . .
    . . .        # . .        # . #

Here that's a press below the top light, then one below each of the two
lights it turned on in the middle row.

Return the list of cells that one such pass presses. The Hint button marks
them. Right now this returns an empty list, so the hint finds nothing.

This is the hardest step. One way to do it:

  1. Make an empty list for the presses, and a name for the board as it
     changes: current = board.
  2. Loop over the rows from the top, leaving out the bottom row: it has no
     row below it.
  3. Inside that, loop over the columns. If the light at Cell(col, row) is
     on in current:
       - put the cell below it, Cell(col, row + 1), in the list,
       - press it: current = press(current, below).
  4. Return the list.

Why look at current and not at board? Each press also switches lights in
the row below, and that's the row you look at next.

Once only the bottom row is lit, a pass finds nothing to press. Then the
game tries every way to press lights in the top row, chases each with your
function, and marks the one that switches every light off.
"""

from games.lightsout.model import Board, Cell
from learn.lightsout.step01_is_lit import is_lit
from learn.lightsout.step04_press import press


def chase_hint(board: Board) -> list[Cell]:
    # TODO: replace this line.
    return []
