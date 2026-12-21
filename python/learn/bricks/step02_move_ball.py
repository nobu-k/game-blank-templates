"""
Step 2: move the ball

The ball knows where its middle is, `x` and `y`, and how fast it goes: `vx`
units a second to the right, and `vy` units a second down. A negative `vx`
means it goes left, and a negative `vy` that it goes up. This ball goes right
and up:

    Ball(x=100.0, y=200.0, vx=150.0, vy=-200.0)

The game calls this function many times a second, with the `seconds` that
went by. Return the ball moved on by that much time. In 0.5 seconds, the ball
above goes 75 to the right and 100 up:

    Ball(x=175.0, y=100.0, vx=150.0, vy=-200.0)

Its speed, `vx` and `vy`, stays the same.

Right now this returns the ball as it is, so a launched ball hangs in the
air. A Ball can't be changed once it's made, so make a new one:
replace(ball, x=5) is a copy of `ball` with another `x`, and the same `y`,
`vx` and `vy`. replace can change more than one at a time.
"""

from dataclasses import replace

from games.bricks.model import Ball


def move_ball(ball: Ball, seconds: float) -> Ball:
    # TODO: move the ball.
    return ball
