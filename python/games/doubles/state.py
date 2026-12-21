"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step function takes `rules`: the module with
the step functions.
"""

from __future__ import annotations

import random as randomness
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.doubles.model import SIZE, TARGET, Board, Cell, Direction, GameState, Moved, Turn


def empty_board() -> Board:
    return [[0] * SIZE for _ in range(SIZE)]


def copy_board(board: Board) -> Board:
    """A copy to hand to a step function, so one that changes its board can't
    change the turns the game keeps."""
    return [list(row) for row in board]


def checked_board(board, name: str) -> Board:
    """board, if a step function gave back a board. A clear message if it didn't."""
    if not isinstance(board, (list, tuple)) or not all(isinstance(row, (list, tuple)) for row in board):
        raise TypeError(f"{name} gave back {board!r} instead of a board. Does a function forget to return its result?")
    return board


def checked_moved(moved) -> Moved:
    """moved, if move gave back a Moved. A clear message if it didn't."""
    if not isinstance(moved, Moved):
        raise TypeError(f"move gave back {moved!r} instead of a Moved(board, points). Does a function forget to return its result?")
    checked_board(moved.board, "move")
    return moved


def create_board(rules: ModuleType, random: Callable[[], float] = randomness.random) -> Board:
    """A new game's board: two tiles on random squares."""
    board = checked_board(rules.add_random_tile(empty_board(), random), "add_random_tile")
    return checked_board(rules.add_random_tile(copy_board(board), random), "add_random_tile")


def start_game(board: Board, best: int, round: int = 0) -> GameState:
    return GameState(
        best=best,
        best_before=best,
        previous=None,
        present=Turn(board, 0, None, None),
        keep_going=False,
        blocked=None,
        undone=False,
        round=round,
    )


def same_board(a: Board, b: Board) -> bool:
    return len(a) == len(b) and all(list(first) == list(second) for first, second in zip(a, b))


def value_at(board: Board, row: int, col: int):
    """The number on a square, or None off the board. Never raises."""
    if 0 <= row < len(board) and isinstance(board[row], (list, tuple)) and 0 <= col < len(board[row]):
        return board[row][col]
    return None


def find_added(before: Board, after: Board) -> Cell | None:
    """The first square that is empty in before and has a tile in after."""
    for row, line in enumerate(after):
        for col, value in enumerate(line):
            if not value_at(before, row, col) and value:
                return Cell(row, col)
    return None


def is_over(rules: ModuleType, state: GameState) -> bool:
    return not rules.can_move(state.present.board)


def made_target(rules: ModuleType, state: GameState) -> bool:
    highest = rules.highest_tile(state.present.board)
    return isinstance(highest, (int, float)) and highest >= TARGET


def is_waiting(rules: ModuleType, state: GameState) -> bool:
    """Whether the game waits for the player to choose to keep going after the target."""
    return made_target(rules, state) and not state.keep_going and not is_over(rules, state)


def is_record(state: GameState) -> bool:
    """Whether this game beat the best score from before it began."""
    return state.present.score > state.best_before


def move(rules: ModuleType, state: GameState, direction: Direction, random: Callable[[], float] = randomness.random) -> GameState:
    if is_over(rules, state) or is_waiting(rules, state):
        return state
    present = state.present
    moved = checked_moved(rules.move(copy_board(present.board), direction))
    if same_board(moved.board, present.board):
        return replace(state, blocked=direction)
    board = checked_board(rules.add_random_tile(copy_board(moved.board), random), "add_random_tile")
    score = present.score + moved.points
    return replace(
        state,
        best=max(state.best, score),
        previous=present,
        present=Turn(board, score, direction, find_added(moved.board, board)),
        blocked=None,
        undone=False,
    )


def undo(rules: ModuleType, state: GameState) -> GameState:
    after = rules.undo(state)
    if after is state or after == state:
        return state
    if not isinstance(after, GameState):
        raise TypeError(f"undo gave back {after!r} instead of a GameState. Does it forget to return its result?")
    return replace(after, undone=True, blocked=None)


def keep_going(state: GameState) -> GameState:
    return replace(state, keep_going=True)


def new_game(rules: ModuleType, state: GameState, random: Callable[[], float] = randomness.random) -> GameState:
    return start_game(create_board(rules, random), state.best, state.round + 1)
