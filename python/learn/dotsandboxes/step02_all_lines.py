"""
Step 2: list every line

Return all the lines that can be drawn on a board of `size` x `size`
boxes. A board of 2 x 2 boxes has 3 x 3 dots and 12 lines:

    ·───·───·      6 lines across: 2 in each of the 3 rows of dots.
    │   │   │
    ·───·───·      6 lines down: 3 in each of the 2 rows of boxes.
    │   │   │
    ·───·───·

So there are `size + 1` rows of lines across, with `size` lines in each.
And there are `size` rows of lines down, with `size + 1` lines in each.

Make an empty list, fill it with loops and return it. Add each line with
lines.append(Line('across', col, row)). range(size) counts 0, 1, 2 and so
on up to size - 1, and range(size + 1) up to size. The order of the lines
doesn't matter.

The game draws a faint guide for each line in this list, and the computer
picks its lines from it. Right now the list is empty, so there are no
guides, and the computer can't find a line to draw.
"""

from games.dotsandboxes.model import Line


def all_lines(size: int) -> list[Line]:
    # TODO: replace this line.
    return []
