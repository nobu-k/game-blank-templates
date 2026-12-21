"""
Step 9: score

Return the points for breaking a brick in `row`. Row 0 is the top row, and
the higher up a brick is, the more it's worth:

    row        0       1       2      3       4
    brick     red    yellow   blue   green  purple
    points     50      40      30     20      10

Write BRICK_ROWS rather than 5: then your code still works with more rows.

Right now every brick is worth 0, so the score never goes up.
"""

from games.bricks.model import BRICK_ROWS


def brick_points(row: int) -> int:
    # TODO: replace this line.
    return 0
