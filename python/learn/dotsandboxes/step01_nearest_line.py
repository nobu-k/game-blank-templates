"""
Step 1: find the line under the pointer

The board is a grid of dots. The game measures where the pointer is in
boxes, starting from the top left dot: `x` goes to the right and `y` goes
down. Here is the top of a board:

       x = 0     1     2     3
   y = 0   ·     ·     ·     ·

       1   ·     ·     ·     ·
                    *               * is Point(x=1.5, y=1.3)
       2   ·     ·     ·     ·

A line is a Line such as Line(dir='across', col=1, row=2). It starts at the
dot in column `col` and row `row`, and goes 'across' to the dot on its
right, or 'down' to the dot below it. Line('across', 1, 2) makes that line,
and line.dir, line.col and line.row are its parts.

Return the line closest to `point`. Only two lines can be the closest:

  1. The closest line across is in the row of dots nearest to y, so its
     row is round(y). It starts at the dot to the left of the point, so
     its col is math.floor(x).
  2. The closest line down is in the column of dots nearest to x: its col
     is round(x) and its row math.floor(y).
  3. The point is abs(y - row) away from the line across, where `row` is
     that line's row. And it's abs(x - col) away from the line down, where
     `col` is that line's col.
  4. Return the closer line. If both are equally close, the line across.

For the point * above, the line across is Line(dir='across', col=1, row=1),
0.3 away. The line down is Line(dir='down', col=2, row=1), 0.5 away. So
the answer is the line across.

Right now this always returns the top left line, wherever you point.
"""

import math

from games.dotsandboxes.model import Line, Point


def nearest_line(point: Point) -> Line:
    # TODO: replace this line.
    return Line("across", 0, 0)
