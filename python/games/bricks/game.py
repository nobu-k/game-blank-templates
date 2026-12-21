"""The logic of Bricks as small functions, in the order in which the exercises
in learn/bricks/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import math
from dataclasses import replace

from games.bricks.model import (
    BALL_RADIUS,
    BRICK_COLS,
    BRICK_GAP,
    BRICK_HEIGHT,
    BRICK_ROWS,
    BRICK_WIDTH,
    MAX_ANGLE,
    PADDLE_WIDTH,
    WALL_LEFT,
    WALL_TOP,
    Ball,
    Brick,
    Rect,
)


def paddle_x(target: float, width: float) -> float:
    """Where the middle of the paddle goes when the player points at target:
    as close to it as it can be with the whole paddle on a field width wide."""
    half = PADDLE_WIDTH / 2
    return min(max(target, half), width - half)


def move_ball(ball: Ball, seconds: float) -> Ball:
    """The ball seconds later, gone on in a straight line."""
    return replace(ball, x=ball.x + ball.vx * seconds, y=ball.y + ball.vy * seconds)


def bounce_off_walls(ball: Ball, width: float) -> Ball:
    """The ball turned back into a field width wide where it touches the left
    wall, the right wall or the top. The bottom is open."""
    vx, vy = ball.vx, ball.vy
    if ball.x - BALL_RADIUS < 0:
        vx = abs(vx)
    if ball.x + BALL_RADIUS > width:
        vx = -abs(vx)
    if ball.y - BALL_RADIUS < 0:
        vy = abs(vy)
    return replace(ball, vx=vx, vy=vy)


def ball_lost(ball: Ball, height: float) -> bool:
    """Whether all of the ball has dropped below a field height high."""
    return ball.y - BALL_RADIUS > height


def overlaps(ball: Ball, rect: Rect) -> bool:
    """Whether the ball, taken as the square around it, touches rect."""
    return (
        ball.x + BALL_RADIUS > rect.x
        and ball.x - BALL_RADIUS < rect.x + rect.width
        and ball.y + BALL_RADIUS > rect.y
        and ball.y - BALL_RADIUS < rect.y + rect.height
    )


def bounce_off_paddle(ball: Ball, paddle: Rect) -> Ball:
    """The ball after it meets the paddle: going up again, at the same speed,
    at an angle set by where it lands. Straight up in the middle, and
    MAX_ANGLE to the side at the ends. A ball that doesn't touch the paddle
    goes on as it is."""
    if not overlaps(ball, paddle):
        return ball
    middle = paddle.x + paddle.width / 2
    offset = (ball.x - middle) / (paddle.width / 2)
    angle = offset * MAX_ANGLE
    speed = math.sqrt(ball.vx * ball.vx + ball.vy * ball.vy)
    return replace(ball, vx=speed * math.sin(angle), vy=-speed * math.cos(angle))


def hit_brick(ball: Ball, bricks: list[Brick]) -> int | None:
    """The index of the first brick in bricks the ball touches, or None."""
    for index, brick in enumerate(bricks):
        if overlaps(ball, brick):
            return index
    return None


def bounce_off_brick(ball: Ball, brick: Rect) -> Ball:
    """The ball after it hits brick: sent back out of the side it went in
    through, which is the side it is least far in from."""
    from_left = ball.x + BALL_RADIUS - brick.x
    from_right = brick.x + brick.width - (ball.x - BALL_RADIUS)
    from_top = ball.y + BALL_RADIUS - brick.y
    from_bottom = brick.y + brick.height - (ball.y - BALL_RADIUS)
    least = min(from_left, from_right, from_top, from_bottom)
    if least == from_left:
        return replace(ball, vx=-abs(ball.vx))
    if least == from_right:
        return replace(ball, vx=abs(ball.vx))
    if least == from_top:
        return replace(ball, vy=-abs(ball.vy))
    return replace(ball, vy=abs(ball.vy))


def brick_points(row: int) -> int:
    """The points for a brick in row: 10 in the bottom row, 10 more each row up."""
    return (BRICK_ROWS - row) * 10


def build_wall() -> list[Brick]:
    """The bricks a level starts with: BRICK_ROWS rows of BRICK_COLS, row by
    row from the top, and each row from left to right."""
    bricks = []
    for row in range(BRICK_ROWS):
        for col in range(BRICK_COLS):
            bricks.append(
                Brick(
                    x=WALL_LEFT + col * (BRICK_WIDTH + BRICK_GAP),
                    y=WALL_TOP + row * (BRICK_HEIGHT + BRICK_GAP),
                    width=BRICK_WIDTH,
                    height=BRICK_HEIGHT,
                    row=row,
                )
            )
    return bricks


def speed_for(level: int) -> float:
    """How fast the ball goes on level, in units a second."""
    return min(240 + level * 30, 450.0)
