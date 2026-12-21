"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step function takes `rules`: the module with
the step functions.
"""

from __future__ import annotations

import random as random_module
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.lightsout.model import PUZZLE_PRESSES, Board, Cell, GameState, Hint


def is_on_board(board: Board, cell) -> bool:
    col, row = cell
    return 0 <= row < len(board) and 0 <= col < len(board[row])


def cells_switched_by(rules: ModuleType, board: Board, cell: Cell) -> list[Cell]:
    """The lights a press on cell switches: that one and its neighbors."""
    return [Cell(*each) for each in [cell, *rules.neighbors_of(cell)] if is_on_board(board, each)]


def press_all(rules: ModuleType, board: Board, cells) -> Board:
    for cell in cells:
        board = rules.press(board, cell)
    return board


def create_puzzle(rules: ModuleType, size: int, random: Callable[[], float] = random_module.random) -> Board:
    """A new puzzle with at least one light on."""
    board = rules.random_puzzle(size, PUZZLE_PRESSES[size], random)
    # Random presses can cancel each other out. A few tries are plenty.
    tries = 1
    while tries < 10 and rules.is_solved(board):
        board = rules.random_puzzle(size, PUZZLE_PRESSES[size], random)
        tries += 1
    return board


def top_row_presses(rules: ModuleType, board: Board) -> list[Cell]:
    """Once only the bottom row is lit, chasing can't move the lights any further.
    This tries every choice of lights to press in the top row, and returns the
    smallest one after which one more chasing pass switches every light off."""
    width = len(board[0]) if board else 0
    choices = sorted(
        ([Cell(col, 0) for col in range(width) if bits & (1 << col)] for bits in range(2**width)),
        key=len,
    )
    for presses in choices:
        if presses:
            after = press_all(rules, board, presses)
            if rules.is_solved(press_all(rules, after, rules.chase_hint(after))):
                return presses
    return []


def hint_for(rules: ModuleType, board: Board) -> Hint:
    """What the Hint button marks: the next chasing pass, or top-row presses."""
    if rules.is_solved(board):
        return Hint((), False)
    chase = [Cell(*cell) for cell in rules.chase_hint(board)]
    if chase:
        return Hint(tuple(chase), False)
    return Hint(tuple(top_row_presses(rules, board)), True)


def start_game(size: int, board: Board, best: dict[int, int]) -> GameState:
    return GameState(size, best, board, board, 0, None, False)


def hint_after(hint: Hint | None, cell: Cell) -> Hint | None:
    """The hint after pressing cell. The order of presses doesn't matter, so
    pressing a marked light keeps the other marks. Any other press ends the hint."""
    if hint is None or cell not in hint.cells:
        return None
    cells = tuple(each for each in hint.cells if each != cell)
    return replace(hint, cells=cells) if cells else None


def press_light(rules: ModuleType, state: GameState, cell: Cell) -> GameState:
    """The state after pressing the light at cell, if the game takes presses."""
    if rules.is_solved(state.board) or not is_on_board(state.board, cell):
        return state
    board = rules.press(state.board, cell)
    presses = state.presses + 1
    is_record = rules.is_solved(board) and presses < state.best.get(state.size, float("inf"))
    best = {**state.best, state.size: presses} if is_record else state.best
    return replace(state, best=best, board=board, presses=presses, hint=hint_after(state.hint, cell), is_record=is_record)


def show_hint(rules: ModuleType, state: GameState) -> GameState:
    return replace(state, hint=hint_for(rules, state.board))


def restart(state: GameState) -> GameState:
    return start_game(state.size, state.start, state.best)


def new_game(rules: ModuleType, state: GameState, size: int, random: Callable[[], float] = random_module.random) -> GameState:
    return start_game(size, create_puzzle(rules, size, random), state.best)
