"""The logic of SameGame as small functions, in the order in which the
exercises in learn/samegame/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from dataclasses import replace
from typing import Callable

from games.samegame.model import Board, Cell, Column, GameState, Tile


def random_color(colors: int, random: Callable[[], float] = random.random) -> int:
    """A random color number from 0 up to, but not including, colors."""
    return int(random() * colors)


def tile_at(board: Board, cell: Cell) -> Tile | None:
    col, row = cell
    if 0 <= col < len(board) and 0 <= row < len(board[col]):
        return board[col][row]
    return None


def remove_from_column(column: Column, tiles: list[Tile]) -> Column:
    """The column without tiles. Any tiles above them end up further down."""
    return [tile for tile in column if tile not in tiles]


def neighbors_of(cell: Cell) -> list[Cell]:
    """The four cells that share an edge with this one, on the board or not."""
    col, row = cell
    return [Cell(col - 1, row), Cell(col + 1, row), Cell(col, row - 1), Cell(col, row + 1)]


def matching_neighbors(board: Board, cell: Cell) -> list[Cell]:
    """The neighbors whose tile has the same color as the tile at cell."""
    tile = tile_at(board, cell)
    matches = []
    for neighbor in neighbors_of(cell):
        other = tile_at(board, neighbor)
        if tile is not None and other is not None and other.color == tile.color:
            matches.append(neighbor)
    return matches


def group_at(board: Board, start: Cell) -> list[Tile]:
    """Every tile connected by color to the one at start, itself included."""
    group: list[Tile] = []

    def visit(cell: Cell) -> None:
        tile = tile_at(board, cell)
        if tile is None or tile in group:
            return
        group.append(tile)
        for neighbor in matching_neighbors(board, cell):
            visit(neighbor)

    visit(start)
    return group


def is_removable(group: list[Tile]) -> bool:
    return len(group) >= 2


def close_gaps(board: Board) -> Board:
    """The board without its empty columns, so the rest close up to the left."""
    return [column for column in board if len(column) > 0]


def count_tiles(board: Board) -> int:
    return sum(len(column) for column in board)


def group_score(size: int) -> int:
    """Points for removing a group of size tiles."""
    return (size - 2) ** 2 if size >= 2 else 0


def has_moves(board: Board) -> bool:
    """Whether any two neighbors still match."""
    for col, column in enumerate(board):
        for row in range(len(column)):
            if matching_neighbors(board, Cell(col, row)):
                return True
    return False


def clamp_cell(board: Board, cell: Cell) -> Cell:
    """The closest cell with a tile, looking sideways first and then down."""
    col = max(0, min(cell.col, len(board) - 1))
    height = len(board[col]) if board else 0
    return Cell(col, max(0, min(cell.row, height - 1)))


def undo(state: GameState) -> GameState:
    """The state one turn earlier, or the same state if there is none."""
    if not state.past:
        return state
    return replace(state, past=state.past[:-1], present=state.past[-1])
