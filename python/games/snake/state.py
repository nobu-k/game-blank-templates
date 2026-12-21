"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step function takes `rules`: the module with
the step functions.
"""

from __future__ import annotations

import math
import random as random_module
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.snake.model import MAX_TURNS, START_DIRECTION, START_SNAKE, Direction, Ending, GameState


def start_game(rules: ModuleType, best: int, random: Callable[[], float] = random_module.random, round: int = 0) -> GameState:
    snake = list(START_SNAKE)
    return GameState(
        snake=snake,
        direction=START_DIRECTION,
        turns=(),
        food=rules.random_free_cell(list(START_SNAKE), random),
        score=0,
        best=best,
        status="ready",
        wait=0.0,
        is_record=False,
        round=round,
    )


def move_seconds(rules: ModuleType, state: GameState) -> float:
    """Seconds between two moves of the snake."""
    speed = rules.speed_for(len(state.snake))
    # A speed that isn't a number above 0 never moves the snake, as in the web version.
    if isinstance(speed, (int, float)) and not isinstance(speed, bool) and speed > 0:
        return 1 / speed
    return math.inf


def facing(state: GameState) -> Direction:
    """The way the snake faces: where it goes next, as far as anyone knows."""
    return state.turns[-1] if state.turns else state.direction


def steer(rules: ModuleType, state: GameState, requested: Direction) -> GameState:
    """Lines up a turn for a coming move, so quick presses all count, one move
    each. Also starts a game that waits for its first key, or resumes one."""
    if state.status == "over":
        return state
    last = facing(state)
    next_direction = rules.turn(last, requested)
    turns = state.turns
    if next_direction != last and len(turns) < MAX_TURNS:
        turns = (*turns, next_direction)
    if turns is state.turns and state.status == "playing":
        return state
    return replace(state, turns=turns, status="playing")


def end_game(state: GameState, ending: Ending) -> GameState:
    is_record = state.score > state.best
    return replace(state, status="over", ending=ending, is_record=is_record, best=state.score if is_record else state.best)


def advance(rules: ModuleType, state: GameState, seconds: float, random: Callable[[], float] = random_module.random) -> GameState:
    """The game seconds later. The snake moves at most once per call."""
    if state.status != "playing" or state.food is None:
        return state
    wait = state.wait + seconds
    interval = move_seconds(rules, state)
    if not wait >= interval:
        return replace(state, wait=wait)

    direction, turns = (state.turns[0], state.turns[1:]) if state.turns else (state.direction, ())
    snake = rules.move_or_grow(state.snake, direction, state.food)
    if not snake:
        raise ValueError("move_or_grow returned an empty snake")
    head = snake[0]
    if not (isinstance(head, tuple) and len(head) == 2):
        raise TypeError(f"the snake's new head is {head!r}, not a Cell")
    # The snake stays where it was, looking at what it ran into.
    if rules.hits_wall(head):
        return end_game(replace(state, direction=direction, turns=()), "wall")
    if rules.hits_itself(snake):
        return end_game(replace(state, direction=direction, turns=()), "self")

    ate = rules.same_cell(head, state.food)
    food = rules.random_free_cell(snake, random) if ate else state.food
    moved = replace(
        state,
        snake=snake,
        direction=direction,
        turns=turns,
        food=food,
        score=state.score + 1 if ate else state.score,
        wait=wait - interval,
    )
    return moved if food is not None else end_game(moved, "full")


def toggle_pause(state: GameState) -> GameState:
    """Pauses a moving snake, and starts or resumes one that stands still."""
    if state.status == "playing":
        return replace(state, status="paused")
    if state.status == "over":
        return state
    return replace(state, status="playing")


def pause(state: GameState) -> GameState:
    """Pauses a moving snake, for when the window goes out of sight."""
    return replace(state, status="paused") if state.status == "playing" else state


def new_game(rules: ModuleType, state: GameState, random: Callable[[], float] = random_module.random) -> GameState:
    return start_game(rules, state.best, random, state.round + 1)
