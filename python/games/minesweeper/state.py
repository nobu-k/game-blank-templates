"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step function takes `rules`: the module with
the step functions.
"""

from __future__ import annotations

import math
import random
from dataclasses import replace
from types import ModuleType

from games.minesweeper.model import LEVELS, LOST, MAX_SECONDS, PLAYING, READY, WON, Board, Cell, GameState, Level, Square


def level_of(level_id: str) -> Level:
    return next((level for level in LEVELS if level.id == level_id), LEVELS[0])


def create_board(size: int) -> Board:
    return [[Square() for _ in range(size)] for _ in range(size)]


def lay_mines(board: Board, mines: list[Cell]) -> Board:
    taken = {tuple(mine) for mine in mines}
    return [[replace(square, is_mine=True) if (col, row) in taken else square for col, square in enumerate(squares)] for row, squares in enumerate(board)]


def seconds_between(start: float | None, end: float) -> int:
    """Whole seconds from start to end, as the timer shows them."""
    if start is None:
        return 0
    return min(MAX_SECONDS, max(0, math.floor(end - start)))


def revealed_mines(board: Board) -> tuple[Cell, ...]:
    """The mines that have been revealed. If there are any, the game is lost."""
    return tuple(Cell(col, row) for row, squares in enumerate(board) for col, square in enumerate(squares) if square.is_mine and square.is_revealed)


def flag_mines(board: Board) -> Board:
    """Puts a flag on every mine, as the game does when it is won."""
    return [[replace(square, is_flagged=True) if square.is_mine and not square.is_revealed else square for square in squares] for squares in board]


def square_at(board: Board, cell: Cell) -> Square | None:
    if 0 <= cell.row < len(board) and 0 <= cell.col < len(board[cell.row]):
        return board[cell.row][cell.col]
    return None


def is_over(state: GameState) -> bool:
    return state.phase in (WON, LOST)


def start_game(level: str, seed: int, best: dict[str, int]) -> GameState:
    return GameState(level, create_board(level_of(level).size), READY, seed, None, None, (), best, False)


def open_square(rules: ModuleType, state: GameState, cell: Cell, now: float) -> GameState:
    """A click on a square: digs a covered one, chords a revealed one."""
    square = square_at(state.board, cell)
    if is_over(state) or square is None or square.is_flagged:
        return state

    # The mines go down only now, so the first square is never one of them.
    level = level_of(state.level)
    is_first = state.phase == READY
    before = state.board
    if is_first:
        mines = rules.place_mines(level.size, level.mines, cell, random.Random(state.seed).random)
        before = lay_mines(state.board, mines)
    board = rules.chord(before, cell) if square.is_revealed else rules.reveal_area(before, cell)
    if not is_first and board == before:
        return state

    started_at = now if is_first else state.started_at
    exploded = revealed_mines(board)
    if exploded:
        return replace(state, board=rules.reveal_mines(board), phase=LOST, started_at=started_at, ended_at=now, exploded=exploded)

    if rules.is_won(board):
        seconds = seconds_between(started_at, now)
        previous = state.best.get(state.level)
        is_record = previous is None or seconds < previous
        best = {**state.best, state.level: seconds} if is_record else state.best
        return replace(state, board=flag_mines(board), phase=WON, started_at=started_at, ended_at=now, best=best, is_record=is_record)

    return replace(state, board=board, phase=PLAYING, started_at=started_at)


def flag(rules: ModuleType, state: GameState, cell: Cell) -> GameState:
    if is_over(state) or square_at(state.board, cell) is None:
        return state
    board = rules.toggle_flag(state.board, cell)
    return state if board == state.board else replace(state, board=board)


def new_game(state: GameState, level: str, seed: int) -> GameState:
    return start_game(level, seed, state.best)
