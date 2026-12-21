"""
Step 4: count the mines around a square

Every revealed square shows a number, and right now that's how many
neighbors it has. Return how many of them have a mine instead.

Your neighbors_of finds the neighbors. A board has as many rows as columns,
so len(board) is its size. The square at cell itself doesn't count, even if
it has a mine.
"""

from games.minesweeper.model import Board, Cell
from learn.minesweeper.step02_neighbors_of import neighbors_of


def count_mines_around(board: Board, cell: Cell) -> int:
    # TODO: count only the neighbors with a mine.
    return len(neighbors_of(cell, len(board)))
