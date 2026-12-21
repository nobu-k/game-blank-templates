"""Puts the functions in game.py together into a game that can be played.

Every function here takes `rules`: the module with the step functions.
"""

from __future__ import annotations

from dataclasses import replace
from types import ModuleType

from games.samegame.model import CLEAR_BONUS, COLS, ROWS, Board, Cell, GameState, Tile, Turn


def create_board(rules: ModuleType, colors: int) -> Board:
    return [[Tile(col * ROWS + row, rules.random_color(colors)) for row in range(ROWS)] for col in range(COLS)]


def remove_tiles(rules: ModuleType, board: Board, tiles: list[Tile]) -> Board:
    return rules.close_gaps([rules.remove_from_column(column, tiles) for column in board])


def start_game(colors: int, board: Board, best: dict[int, int]) -> GameState:
    return GameState(colors, best, (), Turn(board, 0, False))


def remove(rules: ModuleType, state: GameState, cell: Cell) -> GameState:
    group = rules.group_at(state.present.board, cell)
    if not rules.is_removable(group):
        return state
    board = remove_tiles(rules, state.present.board, group)
    bonus = CLEAR_BONUS if len(board) == 0 else 0
    score = state.present.score + rules.group_score(len(group)) + bonus
    is_record = not rules.has_moves(board) and score > state.best.get(state.colors, 0)
    best = {**state.best, state.colors: score} if is_record else state.best
    return GameState(state.colors, best, (*state.past, state.present), Turn(board, score, is_record))


def restart(state: GameState) -> GameState:
    return replace(state, past=(), present=state.past[0] if state.past else state.present)


def new_game(rules: ModuleType, state: GameState, colors: int) -> GameState:
    return start_game(colors, create_board(rules, colors), state.best)
