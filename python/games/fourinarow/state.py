"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a rule takes `rules`: the module with the step
functions.
"""

from __future__ import annotations

import random as randomness
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.fourinarow.model import COLS, DIRECTIONS, ROWS, Board, Cell, Disc, GameState, LastMove, Level, Opponent, Players, Score, Tally

#: How many discs ahead the computer looks on Hard, its own next included.
#: The web version looks 5 ahead; in Python that can take more than a second
#: a move, so this one looks 4 ahead.
HARD_DEPTH = 4


def other_disc(disc: Disc) -> Disc:
    return "yellow" if disc == "red" else "red"


def opponent_of(players: Players, level: Level) -> Opponent:
    return "friend" if players == 2 else level


def empty_board() -> Board:
    return [[None] * COLS for _ in range(ROWS)]


def is_over(rules: ModuleType, board: Board) -> bool:
    return rules.winner(board) is not None or rules.is_full(board)


def lit_cells(rules: ModuleType, board: Board) -> set[Cell]:
    """Every cell that is part of four in a row: usually none."""
    lit = set()
    for row in range(ROWS):
        for col in range(COLS):
            for direction in DIRECTIONS:
                for cell in rules.line_of_four(board, Cell(col, row), direction) or []:
                    lit.add(Cell(*cell))
    return lit


def start_game(players: Players, level: Level, tally: Tally) -> GameState:
    return GameState(players, level, empty_board(), None, tally)


def add_result(rules: ModuleType, score: Score, board: Board) -> Score:
    """The score with the result of this board added, if its game is over."""
    won = rules.winner(board)
    if won is not None:
        if won.disc == "red":
            return replace(score, red=score.red + 1)
        return replace(score, yellow=score.yellow + 1)
    if rules.is_full(board):
        return replace(score, draws=score.draws + 1)
    return score


def check_board(board, after: str) -> Board:
    """The board as a list of lists, or a clear error if a step gave something else."""
    if not isinstance(board, (list, tuple)) or len(board) != ROWS or any(not isinstance(row, (list, tuple)) or len(row) != COLS for row in board):
        raise TypeError(f"{after} returned {board!r} instead of a board of {ROWS} rows of {COLS} spaces")
    return [list(row) for row in board]


def drop(rules: ModuleType, state: GameState, col: int) -> GameState:
    """The state after the player whose turn it is drops a disc into col."""
    if is_over(rules, state.board):
        return state
    disc = rules.next_disc(state.board)
    board = check_board(rules.drop_disc(state.board, col, disc), "drop_disc")
    if board == state.board:
        return state
    opponent = opponent_of(state.players, state.level)
    score = add_result(rules, state.tally[opponent], board)
    tally = state.tally if score == state.tally[opponent] else {**state.tally, opponent: score}
    return replace(state, board=board, last_move=LastMove(col, disc), tally=tally)


def new_game(state: GameState) -> GameState:
    return start_game(state.players, state.level, state.tally)


def choose_players(state: GameState, players: Players) -> GameState:
    return start_game(players, state.level, state.tally)


def choose_level(state: GameState, level: Level) -> GameState:
    return start_game(state.players, level, state.tally)


def best_columns(rules: ModuleType, board: Board, disc: Disc, depth: int = HARD_DEPTH) -> tuple[list[int], int]:
    """The columns where disc does best if both play well for depth discs,
    this one included, and how well that is: 1, 0 or -1."""
    columns = rules.valid_columns(board)
    results = [rules.minimax(rules.drop_disc(board, col, disc), disc, depth - 1) for col in columns]
    if not results:
        return [], 0
    result = max(results)
    return [col for col, each in zip(columns, results) if each == result], result


def middle_most(columns: list[int]) -> list[int]:
    """The columns nearest to the middle, where most lines of four pass."""
    if not columns:
        return []
    middle = (COLS - 1) / 2
    nearest = min(abs(col - middle) for col in columns)
    return [col for col in columns if abs(col - middle) == nearest]


def computer_move(
    rules: ModuleType,
    board: Board,
    level: Level,
    random: Callable[[], float] = randomness.random,
    depth: int = HARD_DEPTH,
) -> int | None:
    """The column for the computer's next disc, or None if it finds none.

    - Easy: any column with room.
    - Medium: a column that wins, else one that blocks a win, else any.
    - Hard: a column that wins, else one of the best by minimax, nearest to
      the middle. When every column loses, it blocks where it can.
    """

    def pick(columns: list[int]) -> int | None:
        return columns[int(random() * len(columns))] if columns else None

    disc = rules.next_disc(board)
    if level == "easy":
        return pick(rules.valid_columns(board))
    win = rules.winning_column(board, disc)
    if win is not None:
        return win
    block = rules.winning_column(board, other_disc(disc))
    if level == "hard":
        columns, result = best_columns(rules, board, disc, depth)
        if result == -1 and block is not None:
            return block
        return pick(middle_most(columns))
    return block if block is not None else pick(rules.valid_columns(board))
