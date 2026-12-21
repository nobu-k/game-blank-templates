"""The logic of Flood as small functions, in the order in which the
exercises in learn/flood/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from typing import Callable

from games.flood.model import COLORS, CORNER, Board, Cell


def color_at(board: Board, cell: Cell) -> int:
    """The color of the square at cell, a number from 0 to 5."""
    col, row = cell
    return board[row][col]


def neighbors_of(cell: Cell, size: int) -> list[Cell]:
    """The up to four cells that share an edge with this one on a size × size board."""
    col, row = cell
    around = [Cell(col - 1, row), Cell(col + 1, row), Cell(col, row - 1), Cell(col, row + 1)]
    return [each for each in around if 0 <= each.col < size and 0 <= each.row < size]


def recolor(board: Board, cells: list[Cell], color: int) -> Board:
    """A new board on which every cell in cells has the color color."""
    result = [list(squares) for squares in board]
    for col, row in cells:
        result[row][col] = color
    return result


def region(board: Board) -> list[Cell]:
    """The player's region: the top-left square and every square that can be
    reached from it through neighbors of the same color."""
    color = color_at(board, CORNER)
    cells: list[Cell] = []

    def visit(cell: Cell) -> None:
        if color_at(board, cell) != color:
            return
        if cell in cells:
            return
        cells.append(cell)
        for neighbor in neighbors_of(cell, len(board)):
            visit(neighbor)

    visit(CORNER)
    return cells


def is_one_color(board: Board) -> bool:
    """Whether every square has the same color: then the game is won."""
    corner = color_at(board, CORNER)
    return all(color == corner for squares in board for color in squares)


def moves_left(moves: int, limit: int) -> int:
    return limit - moves


def region_size_after(board: Board, color: int) -> int:
    """How many squares the region would have after picking color."""
    return len(region(recolor(board, region(board), color)))


def best_color(board: Board) -> int:
    """The color that grows the region the most. On a tie, the lowest number."""
    best = 0
    best_size = region_size_after(board, 0)
    for color in range(1, COLORS):
        size = region_size_after(board, color)
        if size > best_size:
            best = color
            best_size = size
    return best


def random_board(size: int, colors: int, random: Callable[[], float] = random.random) -> Board:
    """A size × size board of random colors, filled row by row from the top."""
    return [[int(random() * colors) for _ in range(size)] for _ in range(size)]
