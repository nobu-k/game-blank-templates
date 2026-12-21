"""The shapes of Bricks' data, and the numbers that define the game."""

from __future__ import annotations

import math
from dataclasses import dataclass
from typing import Literal

#: The field, in units. x counts from the left wall to the right, and y from
#: the top down, the way the screen does.
WIDTH = 480.0
HEIGHT = 360.0

BALL_RADIUS = 6.0

PADDLE_WIDTH = 72.0
PADDLE_HEIGHT = 10.0
#: Where the top of the paddle is.
PADDLE_Y = 328.0
#: How fast the keys move the paddle, in units a second.
PADDLE_SPEED = 480.0

#: How far from straight up the ball goes when it meets an end of the paddle:
#: 60 degrees. math.sin and math.cos take angles in radians, where half a turn
#: is math.pi.
MAX_ANGLE = math.pi / 3

BRICK_COLS = 10
BRICK_ROWS = 5
BRICK_WIDTH = 44.0
BRICK_HEIGHT = 18.0
#: The space between two bricks, across and down.
BRICK_GAP = 4.0
#: Where the top left corner of the top left brick is.
WALL_LEFT = 2.0
WALL_TOP = 40.0

LIVES = 3


@dataclass(frozen=True)
class Ball:
    """The ball: where its middle is, and how far it moves in a second."""

    x: float
    y: float
    #: Units a second to the right. Below 0, the ball goes left.
    vx: float
    #: Units a second down. Below 0, the ball goes up.
    vy: float


@dataclass(frozen=True)
class Rect:
    """A rectangle by its top left corner and its size."""

    x: float
    y: float
    width: float
    height: float


@dataclass(frozen=True)
class Brick(Rect):
    """A brick is a Rect with a row."""

    #: 0 is the top row. The row sets the color, the mark and the points.
    row: int


#: - serve: the ball waits on the paddle to be launched
#: - playing: the ball is moving
#: - paused: stopped, and can go on
#: - over: out of balls
Status = Literal["serve", "playing", "paused", "over"]

#: Why the ball waits on the paddle: a new game, a lost ball or a new level.
Serve = Literal["start", "missed", "cleared"]

#: Which way the keys push the paddle: -1 left, 0 not at all, 1 right.
Steer = Literal[-1, 0, 1]


@dataclass(frozen=True)
class GameState:
    ball: Ball
    #: Where the middle of the paddle is.
    paddle: float
    steer: Steer
    #: The bricks still standing.
    bricks: list[Brick]
    #: The last few bricks broken, oldest first, so the screen can burst them.
    broken: list[Brick]
    #: How many bricks this game has broken.
    hits: int
    lives: int
    level: int
    score: int
    best: int
    status: Status
    serve: Serve
    #: Whether this game ended with a new best score.
    is_record: bool
