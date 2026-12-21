"""
Step 4: lose a ball

Return True once all of the ball has dropped out of the bottom of a field
`height` units high: its top edge, `ball.y - BALL_RADIUS`, is further down
than `height`. y grows downward, so further down means a bigger number.
Return False while any of the ball is still on the field.

    |                         |
    |        (=======)        |
    +-------------------------+   y is 360
              o                   ball.y is 362: not lost yet

              o                   ball.y is 370: lost

Then the game takes a life and puts a new ball on the paddle.

Right now this always says False, so a missed ball is gone for good.
"""

from games.bricks.model import BALL_RADIUS, Ball


def ball_lost(ball: Ball, height: float) -> bool:
    # TODO: replace this line.
    return False
