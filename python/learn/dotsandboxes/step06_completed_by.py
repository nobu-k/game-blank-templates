"""
Step 6: find the boxes a line completes

A line completes a box when the box has three sides drawn already, and the
line is the fourth. `lines` are the lines drawn so far, and `line` is the
one you point at, which isn't drawn yet.

    ·───·───·
    │   ║   │      The line ║ completes both boxes at the top,
    ·───·───·      and the line ═══ completes the box at the bottom left.
    │   │
    ·═══·   ·

Return the boxes next to `line` (your boxes_of) that have three sides
drawn (your sides_drawn).

Right now this returns every box next to the line. So when you point at a
line, the game shows your mark in the boxes on both sides, as if the line
would take them all.
"""

from games.dotsandboxes.model import Box, Line
from learn.dotsandboxes.step04_sides_drawn import sides_drawn
from learn.dotsandboxes.step05_boxes_of import boxes_of


def completed_by(lines: list[Line], line: Line, size: int) -> list[Box]:
    # TODO: keep only the boxes that have three sides drawn already.
    return boxes_of(line, size)
