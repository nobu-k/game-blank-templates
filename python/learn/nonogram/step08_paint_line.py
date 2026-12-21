"""
Step 8: paint a line

Clicking squares one at a time takes long. Dragging is quicker: press on a
square, move along its row or its column, and every square on the way gets
the same mark. Whenever the mouse reaches a new square, the game asks this
function which cells to mark: the ones from `start`, where you pressed, to
`end`, where the mouse is now.

The line stays straight. It goes along the row of start if end is more
columns away than rows, and along the column of start if not:

    . . . . .                  . . . . .
    . S . . .                  . # # # .
    . . . E .      --->        . . . . .
    . . . . .                  . . . . .

    E is 2 columns and 1 row away from S, so the line goes along the row
    of S, as far as the column of E.

Return a list of the cells of the line, start and the last one included,
such as Cell(1, 1), Cell(2, 1) and Cell(3, 1) here. Their order doesn't
matter. Watch out: end can be on the left of start, or above it.

abs(x) is x without its minus sign, if it has one. min(a, b) is the smaller
of two numbers, and max(a, b) the bigger one. And range(a, b + 1) goes from
a up to and including b.

Right now this returns only start, so a click marks a square, but a drag
doesn't mark any more of them.
"""

from games.nonogram.model import Cell


def paint_line(start: Cell, end: Cell) -> list[Cell]:
    # TODO: replace this line.
    return [start]
