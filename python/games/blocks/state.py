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

from games.blocks.model import (
    BLOCKS,
    BOX_SIZES,
    CLEAR_SECONDS,
    COLS,
    LOCK_SECONDS,
    ROWS,
    ROWS_PER_LEVEL,
    SHAPES,
    Clear,
    GameState,
    Piece,
    Shape,
    Well,
)

Random = Callable[[], float]


def empty_well() -> Well:
    return [[None] * COLS for _ in range(ROWS)]


def level_for(lines: int) -> int:
    """The level, which starts at 1 and goes up every ten rows cleared."""
    return 1 + lines // ROWS_PER_LEVEL


def spawn(shape: Shape) -> Piece:
    """A new piece of shape, at the top of the well in the middle."""
    if shape not in SHAPES:
        raise ValueError(f"next_from_bag gave the shape {shape!r}, which isn't one of {', '.join(SHAPES)}")
    col = (COLS - BOX_SIZES[shape]) // 2
    return Piece(shape, BLOCKS[shape], col, 0)


def draw(rules: ModuleType, bag, random: Random):
    """The learner's next_from_bag, as a shape and the bag that's left."""
    shape, rest = rules.next_from_bag(bag, random)
    return shape, rest


def start_game(rules: ModuleType, best: int, random: Random = random_module.random) -> GameState:
    first, bag = draw(rules, (), random)
    second, bag = draw(rules, bag, random)
    return GameState(
        well=empty_well(),
        piece=spawn(first),
        next=second,
        bag=bag,
        clearing=(),
        score=0,
        lines=0,
        best=best,
        status="ready",
        wait=0.0,
        is_record=False,
    )


def fall_seconds(rules: ModuleType, state: GameState) -> float:
    """Seconds a piece takes to fall one row at the current level."""
    speed = rules.speed_for(level_for(state.lines))
    # A speed that isn't a number above 0 never lets the piece fall, as in the web version.
    if isinstance(speed, (int, float)) and not isinstance(speed, bool) and speed > 0:
        return 1 / speed
    return math.inf


def landing(rules: ModuleType, well: Well, piece: Piece) -> Piece:
    """Where the piece lands if it drops straight down."""
    return rules.move_piece(piece, 0, rules.drop_distance(well, piece))


def end_game(state: GameState) -> GameState:
    is_record = state.score > state.best
    return replace(state, status="over", is_record=is_record, best=state.score if is_record else state.best)


def spawn_next(rules: ModuleType, state: GameState, well: Well, random: Random) -> GameState:
    """The next piece comes in at the top. If it doesn't fit, the game is over."""
    piece = spawn(state.next)
    following, bag = draw(rules, state.bag, random)
    spawned = replace(state, well=well, piece=piece, next=following, bag=bag, clearing=(), wait=0.0)
    return spawned if rules.fits(well, rules.cells_of(piece)) else end_game(spawned)


def lock(rules: ModuleType, state: GameState, piece: Piece, random: Random) -> GameState:
    """Puts the piece in the well. Rows it fills start to flash, and score."""
    well = rules.lock_piece(state.well, piece)
    # Only rows the piece landed in can have just become full.
    landed = [cell[1] for cell in rules.cells_of(piece)]
    rows = tuple(row for row in rules.full_rows(well) if row in landed)
    if not rows:
        return spawn_next(rules, state, well, random)

    level = level_for(state.lines)
    lines = state.lines + len(rows)
    points = rules.score_for(len(rows), level)
    reached = level_for(lines)
    return replace(
        state,
        well=well,
        piece=None,
        clearing=rows,
        wait=0.0,
        score=state.score + points,
        lines=lines,
        last_clear=Clear(len(rows), points, reached if reached > level else None),
    )


def advance(rules: ModuleType, state: GameState, seconds: float, random: Random = random_module.random) -> GameState:
    """The game seconds later. The piece falls at most one row per call, and
    locks once it has lain on something for a moment."""
    if state.status != "playing":
        return state
    wait = state.wait + seconds
    piece, well = state.piece, state.well

    # Full rows flash for a moment, then go, and the next piece comes.
    if piece is None:
        if not wait >= CLEAR_SECONDS:
            return replace(state, wait=wait)
        return spawn_next(rules, state, rules.clear_rows(well, state.clearing), random)

    interval = fall_seconds(rules, state)
    below = rules.move_piece(piece, 0, 1)
    if rules.fits(well, rules.cells_of(below)):
        if not wait >= interval:
            return replace(state, wait=wait)
        # Never more than one row behind, however long a frame took.
        return replace(state, piece=below, wait=min(wait - interval, interval))
    if not wait >= max(interval, LOCK_SECONDS):
        return replace(state, wait=wait)
    return lock(rules, state, piece, random)


def play(state: GameState, act: Callable[[GameState, Piece], GameState]) -> GameState:
    """Lets the player act on the piece. Starts a game that waits for its first
    key; does nothing while paused, after the end, or while rows flash."""
    if state.status in ("paused", "over"):
        return state
    started = replace(state, status="playing") if state.status == "ready" else state
    return act(started, started.piece) if started.piece is not None else started


def move(rules: ModuleType, state: GameState, dx: int) -> GameState:
    """One column to the left (-1) or to the right (1)."""

    def act(current: GameState, piece: Piece) -> GameState:
        moved = rules.move_piece(piece, dx, 0)
        return replace(current, piece=moved) if rules.fits(current.well, rules.cells_of(moved)) else current

    return play(state, act)


def turn(rules: ModuleType, state: GameState) -> GameState:
    def act(current: GameState, piece: Piece) -> GameState:
        turned = rules.wall_kick(current.well, rules.rotate(piece))
        return replace(current, piece=turned) if turned is not None else current

    return play(state, act)


def soft_drop(rules: ModuleType, state: GameState, random: Random = random_module.random) -> GameState:
    """One row down, or locks a piece that lies on something."""

    def act(current: GameState, piece: Piece) -> GameState:
        below = rules.move_piece(piece, 0, 1)
        if rules.fits(current.well, rules.cells_of(below)):
            return replace(current, piece=below, wait=0.0)
        return lock(rules, current, piece, random)

    return play(state, act)


def hard_drop(rules: ModuleType, state: GameState, random: Random = random_module.random) -> GameState:
    """All the way down, and locks."""
    return play(state, lambda current, piece: lock(rules, current, landing(rules, current.well, piece), random))


def toggle_pause(state: GameState) -> GameState:
    """Pauses a game in play, and starts or resumes one that stands still."""
    if state.status == "playing":
        return replace(state, status="paused")
    if state.status == "over":
        return state
    return replace(state, status="playing")


def pause(state: GameState) -> GameState:
    """Pauses a game in play, for when the window goes out of sight."""
    return replace(state, status="paused") if state.status == "playing" else state


def new_game(rules: ModuleType, state: GameState, random: Random = random_module.random) -> GameState:
    return start_game(rules, state.best, random)
