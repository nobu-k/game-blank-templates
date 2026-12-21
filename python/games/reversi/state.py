"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a rule takes `rules`: the module with the step
functions. What the step functions return is checked on the way, so that a
learner's mistake shows as a clear message on the crash screen.
"""

from __future__ import annotations

import random as randomness
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.reversi.model import PLAYERS, SIZE, Board, Cell, GameState, Level, Move, Player, Players


def other_player(player: Player) -> Player:
    return "purple" if player == "yellow" else "yellow"


def is_on_board(cell: Cell) -> bool:
    col, row = cell
    return 0 <= col < SIZE and 0 <= row < SIZE


def as_cell(value) -> Cell | None:
    """value as a Cell, or None if it isn't a pair of whole numbers."""
    if isinstance(value, tuple) and len(value) == 2 and all(isinstance(each, int) and not isinstance(each, bool) for each in value):
        return Cell(*value)
    return None


def as_cells(value, name: str) -> list[Cell]:
    """What the step function name returned, as a list of cells."""
    if not isinstance(value, (list, tuple)):
        raise TypeError(f"{name} returned {value!r} instead of a list of cells")
    cells = []
    for item in value:
        cell = as_cell(item)
        if cell is None:
            raise TypeError(f"{name} returned a list with {item!r} in it, which isn't a cell")
        cells.append(cell)
    return cells


def as_board(value, name: str) -> Board:
    """What the step function name returned, as a board of SIZE rows of SIZE squares."""
    if (
        isinstance(value, (list, tuple))
        and len(value) == SIZE
        and all(isinstance(squares, (list, tuple)) and len(squares) == SIZE for squares in value)
        and all(square is None or square in PLAYERS for squares in value for square in squares)
    ):
        return [list(squares) for squares in value]
    raise TypeError(f"{name} returned {value!r} instead of a board of {SIZE} rows of {SIZE} squares")


def as_player(value, name: str) -> Player | None:
    if value is None or value in PLAYERS:
        return value
    raise TypeError(f"{name} returned {value!r} instead of 'yellow', 'purple' or None")


def copy_board(board: Board) -> Board:
    return [list(squares) for squares in board]


def start_board() -> Board:
    """An empty board with two discs of each player crossed in the middle."""
    board: Board = [[None] * SIZE for _ in range(SIZE)]
    middle = SIZE // 2
    board[middle - 1][middle - 1] = "purple"
    board[middle - 1][middle] = "yellow"
    board[middle][middle - 1] = "yellow"
    board[middle][middle] = "purple"
    return board


def start_game(players: Players, level: Level) -> GameState:
    return GameState(players, level, start_board(), "yellow", None, None)


def is_legal(rules: ModuleType, board: Board, cell: Cell, player: Player) -> bool:
    return cell in as_cells(rules.legal_moves(board, player), "legal_moves")


def flips(rules: ModuleType, board: Board, cell: Cell, player: Player) -> list[Cell]:
    """The discs a disc on cell flips, leaving out any cells off the board."""
    return [flip for flip in as_cells(rules.flips_for(board, cell, player), "flips_for") if is_on_board(flip)]


def play_move(rules: ModuleType, board: Board, cell: Cell, player: Player) -> Board:
    """The board after player puts a disc on cell and flips what it traps."""
    placed = rules.place_discs(copy_board(board), [cell, *flips(rules, board, cell, player)], player)
    return as_board(placed, "place_discs")


def place(rules: ModuleType, state: GameState, cell: Cell) -> GameState:
    """The state after the player whose turn it is puts a disc on cell."""
    board, turn = state.board, state.turn
    if turn is None or not is_on_board(cell) or not is_legal(rules, board, cell, turn):
        return state
    flipped = flips(rules, board, cell, turn)
    after = as_board(rules.place_discs(copy_board(board), [cell, *flipped], turn), "place_discs")
    if after == board:
        return state
    next_turn = as_player(rules.next_player(after, turn), "next_player")
    return replace(
        state,
        board=after,
        turn=next_turn,
        last_move=Move(turn, cell, tuple(flipped)),
        passed=other_player(turn) if next_turn == turn else None,
    )


def new_game(state: GameState) -> GameState:
    return start_game(state.players, state.level)


def choose_players(state: GameState, players: Players) -> GameState:
    return start_game(players, state.level)


def choose_level(state: GameState, level: Level) -> GameState:
    return start_game(state.players, level)


def square_values(rules: ModuleType) -> list[list[int]]:
    """What square_value says about every square, row by row."""
    values = []
    for row in range(SIZE):
        line = []
        for col in range(SIZE):
            value = rules.square_value(Cell(col, row))
            if not isinstance(value, (int, float)) or isinstance(value, bool):
                raise TypeError(f"square_value returned {value!r} instead of a number")
            line.append(value)
        values.append(line)
    return values


def position_score(values: list[list[int]], board: Board, player: Player) -> float:
    """The values of the squares that player holds, minus those of the squares
    the other player holds."""
    score = 0
    for row, squares in enumerate(board):
        for col, square in enumerate(squares):
            if square is not None:
                score += values[row][col] if square == player else -values[row][col]
    return score


def computer_move(
    rules: ModuleType,
    board: Board,
    player: Player,
    level: Level,
    random: Callable[[], float] = randomness.random,
) -> Cell | None:
    """The cell for the computer's next disc, or None if it finds none.

    - Easy: any move.
    - Medium: the move that flips the most discs.
    - Hard: the move after which it holds the best squares, as square_value
      rates them, even after the other player's best answer. Of equally good
      moves, one that leaves the other player the fewest moves.
    """

    def pick(cells: list[Cell]) -> Cell | None:
        return cells[int(random() * len(cells))] if cells else None

    moves = [move for move in as_cells(rules.legal_moves(board, player), "legal_moves") if is_on_board(move)]
    if level == "easy":
        return pick(moves)
    if level == "medium":
        return as_cell(rules.most_flips(board, player))

    other = other_player(player)
    values = square_values(rules)
    rated = []
    for move in moves:
        after = play_move(rules, board, move, player)
        replies = [reply for reply in as_cells(rules.legal_moves(after, other), "legal_moves") if is_on_board(reply)]
        if replies:
            score = min(position_score(values, play_move(rules, after, reply, other), player) for reply in replies)
        else:
            score = position_score(values, after, player)
        rated.append((move, score, len(replies)))
    if not rated:
        return None
    best_score = max(score for _, score, _ in rated)
    best = [(move, replies) for move, score, replies in rated if score == best_score]
    fewest = min(replies for _, replies in best)
    return pick([move for move, replies in best if replies == fewest])
