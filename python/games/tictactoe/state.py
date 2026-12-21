"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a rule takes `rules`: the module with the step
functions.
"""

from __future__ import annotations

import random as randomness
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.tictactoe.model import LINES, Board, GameState, Level, Line, Mark, Opponent, Players, Score, Tally


def other_mark(mark: Mark) -> Mark:
    return "O" if mark == "X" else "X"


def opponent_of(players: Players, level: Level) -> Opponent:
    return "friend" if players == 2 else level


def is_over(rules: ModuleType, board: Board) -> bool:
    return rules.winner(board) is not None or rules.is_full(board)


def lit_lines(rules: ModuleType, board: Board) -> list[Line]:
    """Every line with three in a row: usually none, at most two."""
    return [line for line in LINES if rules.three_in_a_row(board, line)]


def start_game(players: Players, level: Level, tally: Tally) -> GameState:
    return GameState(players, level, [None] * 9, None, tally)


def add_result(rules: ModuleType, score: Score, board: Board) -> Score:
    """The score with the result of this board added, if its game is over."""
    won = rules.winner(board)
    if won == "X":
        return replace(score, x=score.x + 1)
    if won == "O":
        return replace(score, o=score.o + 1)
    if won is None and rules.is_full(board):
        return replace(score, draws=score.draws + 1)
    return score


def place(rules: ModuleType, state: GameState, square: int) -> GameState:
    """The state after the player whose turn it is puts a mark on square."""
    if is_over(rules, state.board):
        return state
    board = rules.place_mark(state.board, square, rules.next_mark(state.board))
    if not isinstance(board, (list, tuple)) or len(board) != 9:
        raise TypeError(f"place_mark returned {board!r} instead of a board of nine squares")
    board = list(board)
    if board == state.board:
        return state
    opponent = opponent_of(state.players, state.level)
    score = add_result(rules, state.tally[opponent], board)
    tally = state.tally if score == state.tally[opponent] else {**state.tally, opponent: score}
    return replace(state, board=board, last_move=square, tally=tally)


def new_game(state: GameState) -> GameState:
    return start_game(state.players, state.level, state.tally)


def choose_players(state: GameState, players: Players) -> GameState:
    return start_game(players, state.level, state.tally)


def choose_level(state: GameState, level: Level) -> GameState:
    return start_game(state.players, level, state.tally)


def best_squares(rules: ModuleType, board: Board, mark: Mark) -> list[int]:
    """The free squares where mark does best if both play perfectly after it."""
    squares = rules.empty_squares(board)
    scores = [rules.minimax(rules.place_mark(board, square, mark), mark) for square in squares]
    if not scores:
        return []
    best = max(scores)
    return [square for square, score in zip(squares, scores) if score == best]


def computer_move(
    rules: ModuleType,
    board: Board,
    level: Level,
    random: Callable[[], float] = randomness.random,
) -> int | None:
    """The square for the computer's next mark, or None if it finds none.

    - Easy: any free square.
    - Medium: a square that wins, else one that blocks a win, else any.
    - Hard: a square that wins, else one of the best squares by minimax.
    """

    def pick(squares: list[int]) -> int | None:
        return squares[int(random() * len(squares))] if squares else None

    mark = rules.next_mark(board)
    if level == "easy":
        return pick(rules.empty_squares(board))
    win = rules.winning_move(board, mark)
    if win is not None:
        return win
    if level == "hard":
        return pick(best_squares(rules, board, mark))
    block = rules.winning_move(board, other_mark(mark))
    return block if block is not None else pick(rules.empty_squares(board))
