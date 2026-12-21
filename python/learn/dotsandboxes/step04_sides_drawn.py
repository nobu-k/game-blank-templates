"""
Step 4: count the sides of a box

A box is a Box such as Box(col=1, row=0): the column and the row of its
top left dot. These are its four sides:

    ·───·      top:    Line('across', col, row)
    │   │      bottom: Line('across', col, row + 1)
    ·───·      left:   Line('down', col, row)
               right:  Line('down', col + 1, row)

Return how many of them are in `lines`, the lines drawn so far: a number
from 0 to 4. Your is_drawn from step 3 tells you whether a side is drawn.

The game lights up every box with three sides drawn: whoever draws the
fourth side will take it. Right now this always says 0, so no box lights up.
"""

from games.dotsandboxes.model import Box, Line
from learn.dotsandboxes.step03_is_drawn import is_drawn


def sides_drawn(lines: list[Line], box: Box) -> int:
    # TODO: replace this line.
    return 0
