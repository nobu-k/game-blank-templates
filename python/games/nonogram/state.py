"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step function takes `rules`: the module
with the step functions.
"""

from __future__ import annotations

import math
import random as random_module
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.nonogram.model import (
    MAX_SECONDS,
    PICTURE_COLORS,
    RANDOM_TRIES,
    Cell,
    Clues,
    GameState,
    Grid,
    Kind,
    Mark,
    Stroke,
    Tool,
)
from games.nonogram.pictures import PICTURES
from games.nonogram.solver import solve_by_lines


def copy_of(grid: Grid) -> Grid:
    """A new grid with the same marks, so a step function that changes what it
    gets can't change the game's own grids."""
    return [list(line) for line in grid] if isinstance(grid, list) else []


def clues_for(rules: ModuleType, picture: Grid) -> Clues:
    """The numbers beside the rows and above the columns of a picture."""
    picture = copy_of(picture)
    lines = range(len(picture))
    return Clues(
        rows=[rules.runs_of(rules.row_of(picture, row)) for row in lines],
        columns=[rules.runs_of(rules.column_of(picture, col)) for col in lines],
    )


def copy_clues(clues: Clues) -> Clues:
    def copy(clue):
        return list(clue) if isinstance(clue, (list, tuple)) else clue

    return Clues([copy(clue) for clue in clues.rows], [copy(clue) for clue in clues.columns])


def empty_grid(size: int) -> Grid:
    return [["empty"] * size for _ in range(size)]


def paint(grid: Grid, cells, was: Mark, mark: Mark) -> Grid:
    """The grid with mark on each of cells that holds was."""
    keys = {(cell[0], cell[1]) for cell in cells}
    return [[mark if each == was and (col, row) in keys else each for col, each in enumerate(line)] for row, line in enumerate(grid)]


def mark_for(rules: ModuleType, tool: Tool, mark: Mark) -> Mark:
    """What a tool makes of a mark. Crossing out a cross takes it away."""
    if tool == "fill":
        return rules.next_mark(mark)
    return "empty" if mark == "crossed" else "crossed"


def seconds_between(start: float | None, end: float) -> int:
    """Whole seconds from start to end, as the clock shows them."""
    if start is None:
        return 0
    return min(MAX_SECONDS, max(0, math.floor(end - start)))


def format_time(seconds: int) -> str:
    """Whole seconds as minutes and seconds, such as 1:05."""
    return f"{seconds // 60}:{seconds % 60:02d}"


def pick_picture(size: int, last: int | None, random: Callable[[], float]) -> int:
    """A random picture of the size, other than the one played last."""
    choices = [number for number in range(len(PICTURES[size])) if number != last]
    return choices[int(random() * len(choices))]


def random_puzzle(rules: ModuleType, size: int, random: Callable[[], float]) -> Grid:
    """A random picture whose clues lead to it without guessing. After
    RANDOM_TRIES pictures that all need guessing, the last one will do: any
    grid that fits the clues counts as solved."""
    picture = rules.random_picture(size, random)
    for _ in range(1, RANDOM_TRIES):
        if solve_by_lines(clues_for(rules, picture), size) is not None:
            break
        picture = rules.random_picture(size, random)
    return picture


def start_game(rules: ModuleType, size: int, kind: Kind, seed: int, best: dict[int, int], last: int | None = None) -> GameState:
    """A new puzzle of the given size and kind, picked with the seed's random
    numbers. last is the picture to skip, so New game never repeats it."""
    random = random_module.Random(seed).random
    fresh = dict(size=size, kind=kind, grid=empty_grid(size), past=(), stroke=None, started_at=None, ended_at=None, best=best, is_record=False)
    if kind == "picture":
        number = pick_picture(size, last, random)
        picture = PICTURES[size][number]
        return GameState(number=number, name=picture.name, color=picture.color, clues=clues_for(rules, picture.grid), **fresh)
    picture = random_puzzle(rules, size, random)
    color = PICTURE_COLORS[int(random() * len(PICTURE_COLORS))]
    return GameState(number=None, name=None, color=color, clues=clues_for(rules, picture), **fresh)


def is_over(state: GameState) -> bool:
    return state.ended_at is not None


def end_stroke(state: GameState) -> GameState:
    """The state with its stroke done, ready for Undo if it changed anything."""
    stroke = state.stroke
    if stroke is None:
        return state
    past = state.past if state.grid == stroke.before else (*state.past, stroke.before)
    return replace(state, stroke=None, past=past)


def press(rules: ModuleType, state: GameState, cell: Cell, tool: Tool, now: float) -> GameState:
    """A button goes down on a square: a stroke begins."""
    if is_over(state):
        return state
    ended = end_stroke(state)
    grid = ended.grid
    was = rules.cell_at(copy_of(grid), cell)
    mark = mark_for(rules, tool, was)
    return replace(
        ended,
        grid=paint(grid, rules.paint_line(cell, cell), was, mark),
        stroke=Stroke(cell, cell, was, mark, grid),
        started_at=state.started_at if state.started_at is not None else now,
    )


def drag(rules: ModuleType, state: GameState, cell: Cell) -> GameState:
    """The stroke reaches another square."""
    stroke = state.stroke
    if is_over(state) or stroke is None or stroke.to == cell:
        return state
    return replace(
        state,
        grid=paint(stroke.before, rules.paint_line(stroke.start, cell), stroke.was, stroke.mark),
        stroke=replace(stroke, to=cell),
    )


def release(rules: ModuleType, state: GameState, now: float) -> GameState:
    """The button comes up: the stroke is done, and it may have solved the puzzle."""
    if is_over(state) or state.stroke is None:
        return state
    following = end_stroke(state)
    if len(following.past) == len(state.past) or not rules.is_solved(copy_of(following.grid), copy_clues(following.clues)):
        return following
    seconds = seconds_between(following.started_at, now)
    previous = state.best.get(state.size)
    is_record = previous is None or seconds < previous
    return replace(
        following,
        ended_at=now,
        is_record=is_record,
        best={**state.best, state.size: seconds} if is_record else state.best,
    )


def undo(state: GameState) -> GameState:
    previous = state.past[-1] if state.past else None
    if is_over(state) or state.stroke is not None or previous is None:
        return state
    return replace(state, grid=previous, past=state.past[:-1])


def clear(state: GameState) -> GameState:
    grid = empty_grid(state.size)
    if is_over(state) or state.stroke is not None or state.grid == grid:
        return state
    return replace(state, grid=grid, past=(*state.past, state.grid))


def new_game(rules: ModuleType, state: GameState, size: int, kind: Kind, seed: int) -> GameState:
    is_same = size == state.size and kind == state.kind
    return start_game(rules, size, kind, seed, state.best, state.number if is_same else None)
