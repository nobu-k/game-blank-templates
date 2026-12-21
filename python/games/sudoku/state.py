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

from games.sudoku.grids import grid_from
from games.sudoku.model import (
    FILLED,
    GIVEN,
    HINT,
    NO_SOLUTION,
    STUCK,
    WRONG,
    GameState,
    Marks,
    Notice,
    Position,
)
from games.sudoku.puzzles import PUZZLES


def cell_at(position: Position) -> int:
    return position.row * 9 + position.col


def position_of(cell: int) -> Position:
    """The row and column of a cell. Worked out here rather than with the
    learner's row_of and col_of, so the selection always stays on the grid."""
    cell = max(0, min(80, cell))
    return Position(cell // 9, cell % 9)


def pick_puzzle(level: str, last: int | None = None, random: Callable[[], float] = random_module.random) -> int:
    """A random puzzle of the level, other than the one played last."""
    choices = [number for number in range(len(PUZZLES[level])) if number != last]
    return choices[int(random() * len(choices))]


def start_game(level: str, number: int, best: dict[str, int], now: float) -> GameState:
    givens, solution = PUZZLES[level][number]
    return GameState(
        level=level,
        number=number,
        givens=grid_from(givens),
        solution=grid_from(solution),
        grid=grid_from(givens),
        marks=[[] for _ in range(81)],
        selected=None,
        pencil=False,
        hints=0,
        started_at=now,
        ended_at=None,
        shown=None,
        best=best,
        is_record=False,
        notice=None,
    )


def is_over(state: GameState) -> bool:
    return state.ended_at is not None


def seconds_taken(state: GameState, now: float) -> int:
    """Whole seconds from the start of the game until it ended, or until now."""
    end = state.ended_at if state.ended_at is not None else now
    return max(0, math.floor(end - state.started_at))


def format_time(seconds: int) -> str:
    """Whole seconds as minutes and seconds, such as 4:05."""
    return f"{seconds // 60}:{seconds % 60:02d}"


def with_marks(all_marks: list[Marks], cell: int, marks: Marks) -> list[Marks]:
    return [marks if other == cell else each for other, each in enumerate(all_marks)]


def place(rules: ModuleType, state: GameState, cell: int, digit: int, now: float) -> GameState:
    """The state with digit in cell. The same digit goes from the pencil marks
    of the cell's peers, and a solved grid ends the game."""
    # Copies, so a function that changes what it gets can't change the state.
    grid = rules.set_value(list(state.grid), cell, digit)
    around = set(rules.peers(cell))
    marks = [
        [mark for mark in each if mark != digit] if digit != 0 and other in around and digit in each else each
        for other, each in enumerate(state.marks)
    ]
    following = replace(state, grid=grid, marks=marks, notice=None)
    if not rules.is_solved(grid):
        return following

    seconds = seconds_taken(state, now)
    best = state.best.get(state.level)
    is_record = state.hints == 0 and (best is None or seconds < best)
    return replace(
        following,
        ended_at=now,
        is_record=is_record,
        best={**state.best, state.level: seconds} if is_record else state.best,
    )


def select(state: GameState, position: Position) -> GameState:
    return replace(state, selected=position, notice=None)


def move(state: GameState, rows: int, cols: int) -> GameState:
    """Moves the selection by rows and cols, staying on the grid. Without one, selects the top left cell."""
    start = state.selected
    if start is None:
        selected = Position(0, 0)
    else:
        selected = Position(max(0, min(8, start.row + rows)), max(0, min(8, start.col + cols)))
    return replace(state, selected=selected, notice=None)


def enter(rules: ModuleType, state: GameState, digit: int, now: float) -> GameState:
    """Writes or pencils in a digit in the selected cell. A 0 erases it."""
    if is_over(state) or state.selected is None:
        return state
    cell = cell_at(state.selected)
    if state.givens[cell] != 0:
        return replace(state, notice=Notice(GIVEN))
    if digit == 0 and state.grid[cell] == 0:
        return replace(state, marks=with_marks(state.marks, cell, []), notice=None)
    if digit != 0 and state.pencil:
        if state.grid[cell] != 0:
            return replace(state, notice=Notice(FILLED))
        marks = rules.toggle_mark(list(state.marks[cell]), digit)
        return replace(state, marks=with_marks(state.marks, cell, marks), notice=None)
    return place(rules, state, cell, digit, now)


def toggle_pencil(state: GameState) -> GameState:
    return replace(state, pencil=not state.pencil, notice=None)


def fill_marks(rules: ModuleType, state: GameState) -> GameState:
    """Pencils the digits that fit into every empty cell."""
    if is_over(state):
        return state
    marks = [rules.candidates(state.grid, cell) if digit == 0 else state.marks[cell] for cell, digit in enumerate(state.grid)]
    return replace(state, marks=marks, notice=None)


def hint(rules: ModuleType, state: GameState, now: float) -> GameState:
    if is_over(state):
        return state
    # A wrong digit would lead the hint astray, so point that out first.
    wrong = next((cell for cell, digit in enumerate(state.grid) if digit != 0 and digit != state.solution[cell]), None)
    if wrong is not None:
        return replace(state, hints=state.hints + 1, selected=position_of(wrong), notice=Notice(WRONG, cell=wrong))
    single = rules.single_candidate(state.grid)
    if single is None:
        return replace(state, notice=Notice(STUCK))
    cell, digit = single.cell, single.digit
    following = place(rules, replace(state, hints=state.hints + 1), cell, digit, now)
    return replace(following, selected=position_of(cell), notice=Notice(HINT, cell=cell, digit=digit))


def give_up(rules: ModuleType, state: GameState, now: float) -> GameState:
    """Shows the solver's solution and ends the game."""
    if is_over(state):
        return state
    shown = rules.solve(list(state.givens))
    if shown is None:
        return replace(state, notice=Notice(NO_SOLUTION))
    return replace(state, shown=shown, ended_at=now, notice=None)


def new_game(state: GameState, level: str, number: int, now: float) -> GameState:
    return start_game(level, number, state.best, now)
