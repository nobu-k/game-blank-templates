"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step function takes `rules`: the module with
the step functions.
"""

from __future__ import annotations

import math
from dataclasses import replace
from types import ModuleType

from games.bricks.model import (
    BALL_RADIUS,
    HEIGHT,
    LIVES,
    PADDLE_HEIGHT,
    PADDLE_SPEED,
    PADDLE_WIDTH,
    PADDLE_Y,
    WIDTH,
    Ball,
    Brick,
    GameState,
    Rect,
    Steer,
)

#: How far from straight up a launched ball goes: 30 degrees.
LAUNCH_ANGLE = math.pi / 6

#: The ball moves this many seconds at a time, which at its top speed is less
#: than a unit, so it can't jump over a brick or the paddle in a long frame.
SUB_STEP = 1 / 480

#: A longer frame counts as this many seconds, as after a pause.
MAX_SECONDS = 0.1

#: How many broken bricks the game keeps, to show them bursting.
MAX_BROKEN = 6


def paddle_rect(paddle: float) -> Rect:
    """The paddle, with its middle at paddle."""
    return Rect(paddle - PADDLE_WIDTH / 2, PADDLE_Y, PADDLE_WIDTH, PADDLE_HEIGHT)


def resting_ball(paddle: float) -> Ball:
    """A ball that sits still on top of the paddle."""
    return Ball(paddle, PADDLE_Y - BALL_RADIUS, 0.0, 0.0)


def launch_side(paddle: float) -> int:
    """Which way a ball launched from paddle goes: toward the middle, 1 right and -1 left."""
    return 1 if paddle <= WIDTH / 2 else -1


def start_game(rules: ModuleType, best: int) -> GameState:
    paddle = WIDTH / 2
    return GameState(
        ball=resting_ball(paddle),
        paddle=paddle,
        steer=0,
        bricks=list(rules.build_wall()),
        broken=[],
        hits=0,
        lives=LIVES,
        level=1,
        score=0,
        best=best,
        status="serve",
        serve="start",
        is_record=False,
    )


def launch(rules: ModuleType, state: GameState) -> GameState:
    """Sends a waiting ball up, at the speed of the level."""
    if state.status != "serve":
        return state
    speed = rules.speed_for(state.level)
    ball = replace(
        state.ball,
        vx=launch_side(state.paddle) * speed * math.sin(LAUNCH_ANGLE),
        vy=-speed * math.cos(LAUNCH_ANGLE),
    )
    return replace(state, ball=ball, status="playing")


def move_paddle(rules: ModuleType, state: GameState, target: float) -> GameState:
    """Moves the paddle as close to target as it goes. A waiting ball comes along."""
    paddle = rules.paddle_x(target, WIDTH)
    if paddle == state.paddle:
        return state
    ball = resting_ball(paddle) if state.status == "serve" else state.ball
    return replace(state, paddle=paddle, ball=ball)


def aim(rules: ModuleType, state: GameState, x: float) -> GameState:
    """The paddle goes where the player points, unless the game stands still."""
    if state.status not in ("serve", "playing"):
        return state
    return move_paddle(rules, state, x)


def steer(state: GameState, steer: Steer) -> GameState:
    """The keys held down push the paddle this way, from now on."""
    return state if steer == state.steer else replace(state, steer=steer)


def end_game(state: GameState) -> GameState:
    is_record = state.score > state.best
    return replace(state, status="over", is_record=is_record, best=state.score if is_record else state.best)


def brick_at(bricks: list[Brick], index) -> Brick | None:
    """The brick at index, or None for None or an index that isn't in the list."""
    if isinstance(index, int) and not isinstance(index, bool) and 0 <= index < len(bricks):
        return bricks[index]
    return None


def advance(rules: ModuleType, state: GameState, seconds: float) -> GameState:
    """The game seconds later. The keys move the paddle, and the ball moves in
    small steps, bouncing and breaking bricks on the way."""
    if state.status not in ("serve", "playing"):
        return state
    time = min(seconds, MAX_SECONDS)
    steered = state if state.steer == 0 else move_paddle(rules, state, state.paddle + state.steer * PADDLE_SPEED * time)
    if steered.status != "playing" or not time > 0:
        return steered

    paddle = paddle_rect(steered.paddle)
    ball, bricks, broken, hits, score = steered.ball, steered.bricks, steered.broken, steered.hits, steered.score
    count = math.ceil(time / SUB_STEP)
    for _ in range(count):
        ball = rules.move_ball(ball, time / count)
        ball = rules.bounce_off_walls(ball, WIDTH)
        ball = rules.bounce_off_paddle(ball, paddle)

        index = rules.hit_brick(ball, bricks)
        brick = brick_at(bricks, index)
        if brick is not None:
            ball = rules.bounce_off_brick(ball, brick)
            bricks = bricks[:index] + bricks[index + 1 :]
            broken = [*broken[1 - MAX_BROKEN :], brick]
            hits += 1
            score += rules.brick_points(brick.row)
            if not bricks:
                return replace(
                    steered,
                    ball=resting_ball(steered.paddle),
                    bricks=list(rules.build_wall()),
                    broken=broken,
                    hits=hits,
                    score=score,
                    level=steered.level + 1,
                    status="serve",
                    serve="cleared",
                )

        if rules.ball_lost(ball, HEIGHT):
            lost = replace(steered, ball=ball, bricks=bricks, broken=broken, hits=hits, score=score)
            if steered.lives <= 1:
                return end_game(replace(lost, lives=0))
            return replace(
                lost,
                ball=resting_ball(steered.paddle),
                lives=steered.lives - 1,
                status="serve",
                serve="missed",
            )
    return replace(steered, ball=ball, bricks=bricks, broken=broken, hits=hits, score=score)


def toggle_pause(rules: ModuleType, state: GameState) -> GameState:
    """Launches a waiting ball, pauses a moving one, or goes on after a pause."""
    if state.status == "serve":
        return launch(rules, state)
    if state.status == "playing":
        return replace(state, status="paused")
    if state.status == "paused":
        return replace(state, status="playing")
    return state


def pause(state: GameState) -> GameState:
    """Pauses a moving ball and lets go of the keys, for when the window goes out of sight."""
    if state.status == "playing":
        return replace(state, status="paused", steer=0)
    return steer(state, 0)


def new_game(rules: ModuleType, state: GameState) -> GameState:
    return start_game(rules, state.best)
