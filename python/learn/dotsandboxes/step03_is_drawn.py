"""
Step 3: draw every line only once

`lines` is the list of lines drawn so far. Return True if `line` is one of
them, and False if it isn't.

Two lines are the same when all three parts are: dir, col and row.

    Line(dir='across', col=1, row=0) and Line(dir='across', col=1, row=0)
        are the same line.
    Line(dir='across', col=1, row=0) and Line(dir='down', col=1, row=0)
        are not: one goes to the right of the dot, the other down.

Python compares Lines part by part: line == other is True when dir, col
and row are all equal. And `in` looks for an equal item in a list.

Right now this always says False. So you can draw a line where there is
one already, and the computer sometimes picks a line that's drawn.
"""

from games.dotsandboxes.model import Line


def is_drawn(lines: list[Line], line: Line) -> bool:
    # TODO: replace this line.
    return False
