"""The logic of Lights Out as small functions, in the order in which the
exercises in learn/lightsout/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from typing import Callable

from games.lightsout.model import Board, Cell


def is_lit(board: Board, cell: Cell) -> bool:
    """Whether the light at cell is on."""
    col, row = cell
    return board[row][col]


def flip(board: Board, cell: Cell) -> Board:
    """A new board with the light at cell switched. Cells off the board change nothing."""
    col, row = cell
    return [[not lit if r == row and c == col else lit for c, lit in enumerate(lights)] for r, lights in enumerate(board)]


def neighbors_of(cell: Cell) -> list[Cell]:
    """The four cells that share an edge with this one, on the board or not."""
    col, row = cell
    return [Cell(col - 1, row), Cell(col + 1, row), Cell(col, row - 1), Cell(col, row + 1)]


def press(board: Board, cell: Cell) -> Board:
    """A new board on which the light at cell and its neighbors are switched."""
    board = flip(board, cell)
    for neighbor in neighbors_of(cell):
        board = flip(board, neighbor)
    return board


def count_lit(board: Board) -> int:
    """How many lights on the whole board are on."""
    return sum(1 for lights in board for lit in lights if lit)


def is_solved(board: Board) -> bool:
    """Whether every light is off."""
    return count_lit(board) == 0


def random_puzzle(size: int, presses: int, random: Callable[[], float] = random.random) -> Board:
    """A size × size puzzle made by pressing presses random lights of a dark
    board. Pressing the same lights again solves it, so it can always be solved."""
    board = [[False] * size for _ in range(size)]
    for _ in range(presses):
        col = int(random() * size)
        row = int(random() * size)
        board = press(board, Cell(col, row))
    return board


def chase_hint(board: Board) -> list[Cell]:
    """The presses of one light-chasing pass: row by row from the top, press the
    light below every light that is on. Afterwards only the bottom row is lit."""
    presses = []
    current = board
    for row in range(len(board) - 1):
        for col in range(len(board)):
            if is_lit(current, Cell(col, row)):
                below = Cell(col, row + 1)
                presses.append(below)
                current = press(current, below)
    return presses
