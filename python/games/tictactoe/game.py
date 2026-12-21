"""The logic of Tic-Tac-Toe as small functions, in the order in which the
exercises in learn/tictactoe/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

from games.tictactoe.model import LINES, Board, Line, Mark


def place_mark(board: Board, square: int, mark: Mark) -> Board:
    """The board with mark on square, or the same board if it's taken."""
    if board[square] is not None:
        return board
    new_board = list(board)
    new_board[square] = mark
    return new_board


def next_mark(board: Board) -> Mark:
    """Whose turn it is. X begins, so it's X's turn whenever both have played
    equally often."""
    return "X" if board.count("X") == board.count("O") else "O"


def empty_squares(board: Board) -> list[int]:
    """The numbers of the squares without a mark, from low to high."""
    return [square for square, mark in enumerate(board) if mark is None]


def three_in_a_row(board: Board, line: Line) -> bool:
    """Whether the three squares of line hold the same mark."""
    a, b, c = line
    return board[a] is not None and board[a] == board[b] == board[c]


def winner(board: Board) -> Mark | None:
    """The mark with three in a row, or None if nobody has one."""
    for line in LINES:
        if three_in_a_row(board, line):
            return board[line[0]]
    return None


def is_full(board: Board) -> bool:
    """Whether every square has a mark."""
    return len(empty_squares(board)) == 0


def winning_move(board: Board, mark: Mark) -> int | None:
    """A square where mark gets three in a row at once, or None if none does."""
    for square in empty_squares(board):
        if winner(place_mark(board, square, mark)) == mark:
            return square
    return None


def minimax(board: Board, mark: Mark) -> int:
    """How the game ends for mark if both players play perfectly from here:
    1 if mark wins, 0 for a draw and -1 if mark loses."""
    won = winner(board)
    if won is not None:
        return 1 if won == mark else -1
    if is_full(board):
        return 0
    turn = next_mark(board)
    results = [minimax(place_mark(board, square, turn), mark) for square in empty_squares(board)]
    return max(results) if turn == mark else min(results)
