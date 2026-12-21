"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step function takes `rules`: the module with
the step functions.
"""

from __future__ import annotations

import random as randomness
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.fifteen.model import SHUFFLE_MOVES, GameState, Tiles


def solved_tiles(size: int) -> Tiles:
    """The solved puzzle: 1, 2, 3 and so on, with the gap last."""
    count = size * size
    return [(index + 1) % count for index in range(count)]


def checked(tiles, name: str) -> Tiles:
    """tiles, if a step function gave back a list. A clear message if it didn't."""
    if not isinstance(tiles, (list, tuple)):
        raise TypeError(f"{name} gave back {tiles!r} instead of a list of tiles. Does a function forget to return its result?")
    return tiles


def create_tiles(rules: ModuleType, size: int, random: Callable[[], float] = randomness.random) -> Tiles:
    solved = solved_tiles(size)
    tiles = checked(rules.shuffle(solved, SHUFFLE_MOVES[size], size, random), "shuffle")
    # Random slides can end up back at the start. Try again, but only a few
    # times, so that an unfinished shuffle in learning mode can't hang the game.
    tries = 1
    while tries < 5 and rules.is_solved(tiles):
        tiles = checked(rules.shuffle(solved, SHUFFLE_MOVES[size], size, random), "shuffle")
        tries += 1
    return tiles


def count_moves(before: Tiles, after: Tiles) -> int:
    """How many tiles slid from before to after: every changed place but the gap's."""
    changed = sum(1 for index, tile in enumerate(before) if index >= len(after) or after[index] != tile)
    return max(0, changed - 1)


def start_game(rules: ModuleType, size: int, tiles: Tiles, best: dict[int, int | None]) -> GameState:
    return GameState(
        size=size,
        start=tiles,
        tiles=tiles,
        previous=None,
        moves=0,
        started_at=None,
        solved_at=None,
        started_solved=rules.is_solved(tiles),
        best=best,
        is_record=False,
    )


def slide(rules: ModuleType, state: GameState, index: int, now: float) -> GameState:
    """A click on the tile at index, or an arrow key that picked it, at the time now."""
    if state.solved_at is not None:
        return state
    tiles = checked(rules.slide_line(list(state.tiles), index, state.size), "slide_line")
    moved = count_moves(state.tiles, tiles)
    if moved == 0:
        return state
    moves = state.moves + moved
    started_at = state.started_at if state.started_at is not None else now
    after = replace(state, tiles=tiles, previous=state.tiles, moves=moves, started_at=started_at)
    if not rules.is_solved(tiles):
        return after
    best = state.best.get(state.size)
    is_record = not state.started_solved and (best is None or moves < best)
    return replace(
        after,
        solved_at=now,
        is_record=is_record,
        best={**state.best, state.size: moves} if is_record else state.best,
    )


def restart(rules: ModuleType, state: GameState) -> GameState:
    return start_game(rules, state.size, state.start, state.best)


def new_game(rules: ModuleType, state: GameState, size: int, tiles: Tiles) -> GameState:
    return start_game(rules, size, tiles, state.best)
