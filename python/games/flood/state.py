"""Puts the functions in game.py together into a game that can be played.

Every function here takes `rules`: the module with the step functions.
"""

from __future__ import annotations

import math
import random
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.flood.model import COLORS, CORNER, MOVE_LIMITS, Board, Cell, GameState, LastMove


def create_board(rules: ModuleType, size: int, random: Callable[[], float] = random.random) -> Board:
    return rules.random_board(size, COLORS, random)


def is_on_board(board: Board, cell) -> bool:
    col, row = cell
    is_whole = all(isinstance(value, int) and not isinstance(value, bool) for value in (col, row))
    return is_whole and 0 <= row < len(board) and 0 <= col < len(board)


def is_lost(rules: ModuleType, state: GameState) -> bool:
    return not rules.is_one_color(state.board) and rules.moves_left(state.moves, MOVE_LIMITS[state.size]) <= 0


def is_over(rules: ModuleType, state: GameState) -> bool:
    return rules.is_one_color(state.board) or is_lost(rules, state)


def start_game(size: int, board: Board, best: dict[int, int]) -> GameState:
    return GameState(size, best, start=board, board=board, moves=0, hint=None, last=None, is_record=False)


def pick(rules: ModuleType, state: GameState, color: int) -> GameState:
    """Floods the region with color. Its own color, or any after the end, does nothing."""
    is_color = isinstance(color, int) and not isinstance(color, bool) and 0 <= color < COLORS
    if not is_color or is_over(rules, state) or color == rules.color_at(state.board, CORNER):
        return state
    cells = rules.region(state.board)
    board = rules.recolor(state.board, cells, color)
    moves = state.moves + 1
    is_record = rules.is_one_color(board) and moves < state.best.get(state.size, math.inf)
    best = {**state.best, state.size: moves} if is_record else state.best
    gained = len(rules.region(board)) - len(cells)
    return replace(state, best=best, board=board, moves=moves, hint=None, last=LastMove(color, gained), is_record=is_record)


def pick_at(rules: ModuleType, state: GameState, cell: Cell) -> GameState:
    """Picks the color of the square at cell."""
    if not is_on_board(state.board, cell):
        return state
    return pick(rules, state, rules.color_at(state.board, cell))


def show_hint(rules: ModuleType, state: GameState) -> GameState:
    if is_over(rules, state):
        return state
    return replace(state, hint=rules.best_color(state.board))


def restart(state: GameState) -> GameState:
    return start_game(state.size, state.start, state.best)


def new_game(rules: ModuleType, state: GameState, size: int, random: Callable[[], float] = random.random) -> GameState:
    return start_game(size, create_board(rules, size, random), state.best)
