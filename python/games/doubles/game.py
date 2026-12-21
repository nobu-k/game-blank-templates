"""The logic of Doubles as small functions, in the order in which the
exercises in learn/doubles/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from dataclasses import replace
from typing import Callable

from games.doubles.model import Board, Cell, Direction, GameState, MergedRow, Moved, Row


def empty_cells(board: Board) -> list[Cell]:
    """Every empty square, row by row from the top, and left to right in a row."""
    cells = []
    for row in range(len(board)):
        for col in range(len(board[row])):
            if board[row][col] == 0:
                cells.append(Cell(row, col))
    return cells


def add_random_tile(board: Board, random: Callable[[], float] = random.random) -> Board:
    """The board with a new tile on a random empty square: a 2, or a 4 about one
    time in ten. A full board stays as it is."""
    cells = empty_cells(board)
    if not cells:
        return board
    cell = cells[int(random() * len(cells))]
    new_board = [list(row) for row in board]
    new_board[cell.row][cell.col] = 2 if random() < 0.9 else 4
    return new_board


def slide_row(row: Row) -> Row:
    """The row with its tiles packed to the left, in the same order."""
    tiles = [value for value in row if value != 0]
    return tiles + [0] * (len(row) - len(tiles))


def merge_row(row: Row) -> MergedRow:
    """A packed row with each pair of equal neighbors merged, from the left, each
    tile at most once, then packed again. Every merged tile scores its number."""
    result = list(row)
    points = 0
    for index in range(len(result) - 1):
        if result[index] != 0 and result[index] == result[index + 1]:
            result[index] *= 2
            result[index + 1] = 0
            points += result[index]
    return MergedRow(slide_row(result), points)


def move_left(board: Board) -> Moved:
    """Every row slid and merged to the left, and the points of all of them."""
    rows = []
    points = 0
    for row in board:
        merged = merge_row(slide_row(row))
        rows.append(merged.row)
        points += merged.points
    return Moved(rows, points)


def rotate(board: Board) -> Board:
    """The board turned a quarter turn clockwise: the left column becomes the top row."""
    return [[row[index] for row in reversed(board)] for index in range(len(board))]


def move(board: Board, direction: Direction) -> Moved:
    """Turns the board until direction points left, moves left, and turns it back."""
    turns = {"left": 0, "down": 1, "right": 2, "up": 3}[direction]
    turned = board
    for _ in range(turns):
        turned = rotate(turned)
    moved = move_left(turned)
    result = moved.board
    for _ in range(4 - turns):
        result = rotate(result)
    return Moved(result, moved.points)


def can_move(board: Board) -> bool:
    """Whether some move would still change the board."""
    if empty_cells(board):
        return True
    return move_left(board).points > 0 or move_left(rotate(board)).points > 0


def highest_tile(board: Board) -> int:
    """The highest number on the board, or 0 if it is empty."""
    highest = 0
    for row in board:
        for value in row:
            highest = max(highest, value)
    return highest


def undo(state: GameState) -> GameState:
    """The state before the last move, or the same state if there is none to take back."""
    if state.previous is None:
        return state
    return replace(state, present=state.previous, previous=None)
