"""Puts the functions in game.py together into a game that can be played.

Every function here takes `rules`: the module with the step functions.
"""

from __future__ import annotations

from dataclasses import replace
from types import ModuleType

from games.pegsolitaire.model import CENTER, SIZE, Board, Cell, GameState

#: Every cell of the grid, row by row from the top, on the board or not.
GRID = [Cell(index % SIZE, index // SIZE) for index in range(SIZE * SIZE)]


def is_in_grid(cell: Cell) -> bool:
    return 0 <= cell.col < SIZE and 0 <= cell.row < SIZE


def create_board(rules: ModuleType) -> Board:
    """The board at the start: a peg in every hole but the center."""
    return [[bool(rules.is_on_board(Cell(col, row))) and Cell(col, row) != CENTER for col in range(SIZE)] for row in range(SIZE)]


def start_game(rules: ModuleType, best: int | None) -> GameState:
    return GameState((create_board(rules),), None, best, False)


def current_board(state: GameState) -> Board:
    return state.history[-1]


def try_jump(rules: ModuleType, state: GameState, from_: Cell, to: Cell) -> GameState:
    """The state after the peg at from_ jumps to to, or the same state if it can't."""
    board = current_board(state)
    if not is_in_grid(from_) or not is_in_grid(to) or not rules.can_jump(board, from_, to):
        return state
    after = rules.jump(board, from_, to)
    is_over = not rules.any_jump_left(after)
    pegs = rules.pegs_left(after)
    is_record = is_over and (state.best is None or pegs < state.best)
    # A peg that can jump again stays picked, so it can go on.
    picked = to if not is_over and len(rules.jumps_from(after, to)) > 0 else None
    return GameState((*state.history, after), picked, pegs if is_record else state.best, is_record)


def pick(rules: ModuleType, state: GameState, cell: Cell) -> GameState:
    """A click or Enter on cell: picks the peg there, or jumps the picked peg
    to the hole there. Any other hole lets go of the picked peg."""
    board = current_board(state)
    if not rules.any_jump_left(board):
        return state
    if rules.peg_at(board, cell):
        if state.picked == cell:
            return state
        return replace(state, picked=cell)
    if state.picked is None:
        return state
    after = try_jump(rules, state, state.picked, cell)
    return replace(state, picked=None) if after is state else after


def let_go(state: GameState) -> GameState:
    return replace(state, picked=None) if state.picked else state


def undo(rules: ModuleType, state: GameState) -> GameState:
    history = rules.undo(list(state.history))
    # Never without a board, whatever undo gives back.
    if not history or len(history) == len(state.history):
        return state
    return replace(state, history=tuple(history), picked=None, is_record=False)


def restart(state: GameState) -> GameState:
    return replace(state, history=state.history[:1], picked=None, is_record=False)
