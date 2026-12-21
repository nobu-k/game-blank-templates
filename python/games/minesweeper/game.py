"""The logic of Minesweeper as small functions, in the order in which the
exercises in learn/minesweeper/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from dataclasses import replace
from typing import Callable

from games.minesweeper.model import Board, Cell


def reveal(board: Board, cell: Cell) -> Board:
    """The board with the square at cell revealed, unless it has a flag."""
    return [
        [
            replace(square, is_revealed=True) if col == cell.col and row == cell.row and not square.is_flagged else square
            for col, square in enumerate(squares)
        ]
        for row, squares in enumerate(board)
    ]


def neighbors_of(cell: Cell, size: int) -> list[Cell]:
    """The up to eight cells around cell on a board of size × size squares."""
    col, row = cell
    neighbors = []
    for r in range(row - 1, row + 2):
        for c in range(col - 1, col + 2):
            is_on_board = 0 <= c < size and 0 <= r < size
            is_itself = c == col and r == row
            if is_on_board and not is_itself:
                neighbors.append(Cell(c, r))
    return neighbors


def place_mines(size: int, count: int, safe_cell: Cell, random: Callable[[], float] = random.random) -> list[Cell]:
    """count different cells at random, none of them on or next to safe_cell."""
    free = []
    for row in range(size):
        for col in range(size):
            is_near_safe_cell = abs(col - safe_cell.col) <= 1 and abs(row - safe_cell.row) <= 1
            if not is_near_safe_cell:
                free.append(Cell(col, row))
    mines = []
    while len(mines) < count and free:
        index = int(random() * len(free))
        mines.append(free.pop(index))
    return mines


def count_mines_around(board: Board, cell: Cell) -> int:
    """How many of the squares around cell have a mine."""
    return len([neighbor for neighbor in neighbors_of(cell, len(board)) if board[neighbor.row][neighbor.col].is_mine])


def reveal_area(board: Board, cell: Cell) -> Board:
    """Reveals the square at cell. If no mines touch it, reveals its neighbors
    the same way, so a whole area without mines opens at once."""
    square = board[cell.row][cell.col]
    if square.is_revealed or square.is_flagged:
        return board
    result = reveal(board, cell)
    if square.is_mine or count_mines_around(board, cell) > 0:
        return result
    for neighbor in neighbors_of(cell, len(board)):
        result = reveal_area(result, neighbor)
    return result


def toggle_flag(board: Board, cell: Cell) -> Board:
    """Puts a flag on a covered square, or takes it away again."""
    return [
        [
            replace(square, is_flagged=not square.is_flagged) if col == cell.col and row == cell.row and not square.is_revealed else square
            for col, square in enumerate(squares)
        ]
        for row, squares in enumerate(board)
    ]


def mines_left(board: Board, mine_count: int) -> int:
    """The number of mines minus the number of flags."""
    flags = sum(1 for squares in board for square in squares if square.is_flagged)
    return mine_count - flags


def is_won(board: Board) -> bool:
    """Whether every square without a mine is revealed."""
    return all(square.is_mine or square.is_revealed for squares in board for square in squares)


def reveal_mines(board: Board) -> Board:
    """The board with every mine revealed, except the ones under a flag."""
    return [[replace(square, is_revealed=True) if square.is_mine and not square.is_flagged else square for square in squares] for squares in board]


def chord(board: Board, cell: Cell) -> Board:
    """Clicking a revealed number: once as many flags as its number surround it,
    reveals all its other neighbors."""
    neighbors = neighbors_of(cell, len(board))
    flags = len([neighbor for neighbor in neighbors if board[neighbor.row][neighbor.col].is_flagged])
    if not board[cell.row][cell.col].is_revealed:
        return board
    if flags != count_mines_around(board, cell):
        return board
    result = board
    for neighbor in neighbors:
        result = reveal_area(result, neighbor)
    return result
