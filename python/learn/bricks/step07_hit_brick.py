"""
Step 7: hit a brick

`bricks` is the list of bricks still standing. A Brick is a Rect with a row,
so `overlaps` works on it too. Return the index of the first brick in the
list that the ball touches: 0 for the first brick, 1 for the second, and so
on. Return None if it touches none. The game then breaks that brick.

Right now this always returns None, so the ball flies through the bricks as
if they weren't there.
"""

from games.bricks.model import Ball, Brick
from learn.bricks.step05_overlaps import overlaps


def hit_brick(ball: Ball, bricks: list[Brick]) -> int | None:
    # TODO: replace this line.
    return None
