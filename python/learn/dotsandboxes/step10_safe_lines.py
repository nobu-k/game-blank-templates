"""
Step 10: play it safe

The computer on Medium tries not to give boxes away. Drawing the third side
of a box gives it away: the other player draws the fourth and takes it.

Return the lines that are safe to draw. Those are the lines that

  - are not drawn yet, and
  - have fewer than 2 sides drawn in each of their boxes, so they don't
    make a third side.

    ·───·   ·
    │              The top left box has 2 sides, so its other 2 sides
    ·   ·   ·      aren't safe. The other 7 free lines are.

    ·   ·───·

Right now this returns an empty list, so the computer on Medium finds no
safe line and draws any line at all.
"""

from games.dotsandboxes.model import Line
from learn.dotsandboxes.step02_all_lines import all_lines
from learn.dotsandboxes.step03_is_drawn import is_drawn
from learn.dotsandboxes.step04_sides_drawn import sides_drawn
from learn.dotsandboxes.step05_boxes_of import boxes_of


def safe_lines(lines: list[Line], size: int) -> list[Line]:
    # TODO: replace this line.
    return []
