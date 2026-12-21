"""The logic of Falling Blocks as small functions, in the order in which the
exercises in learn/blocks/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from dataclasses import replace
from typing import Callable, Sequence

from games.blocks.model import BOX_SIZES, COLS, ROWS, SHAPES, Cell, Draw, Piece, Shape, Well


def move_piece(piece: Piece, dx: int, dy: int) -> Piece:
    """The piece moved dx columns to the right and dy rows down."""
    return replace(piece, col=piece.col + dx, row=piece.row + dy)


def cells_of(piece: Piece) -> list[Cell]:
    """The cells of the well that the piece's four blocks are on."""
    return [Cell(piece.col + col, piece.row + row) for col, row in piece.blocks]


def fits(well: Well, cells: Sequence[Cell]) -> bool:
    """Whether every one of cells is inside the well and empty."""
    return all(0 <= col < COLS and 0 <= row < ROWS and well[row][col] is None for col, row in cells)


def lock_piece(well: Well, piece: Piece) -> Well:
    """The well with the piece's blocks in it, each marked with its shape."""
    rows = [list(row) for row in well]
    for col, row in cells_of(piece):
        rows[row][col] = piece.shape
    return rows


def drop_distance(well: Well, piece: Piece) -> int:
    """How many rows the piece can fall before it lands."""
    distance = 0
    while distance < ROWS and fits(well, cells_of(move_piece(piece, 0, distance + 1))):
        distance += 1
    return distance


def rotate(piece: Piece) -> Piece:
    """The piece turned a quarter turn clockwise in its box."""
    size = BOX_SIZES[piece.shape]
    return replace(piece, blocks=[Cell(size - 1 - row, col) for col, row in piece.blocks])


def wall_kick(well: Well, piece: Piece) -> Piece | None:
    """Where a piece that was just turned can go: where it is, or else one or
    two columns to the side. None if none of those places fits."""
    for dx in [0, -1, 1, -2, 2]:
        moved = move_piece(piece, dx, 0)
        if fits(well, cells_of(moved)):
            return moved
    return None


def full_rows(well: Well) -> list[int]:
    """The numbers of the rows that have no empty square, from the top down."""
    return [index for index, row in enumerate(well) if all(square is not None for square in row)]


def clear_rows(well: Well, rows: Sequence[int]) -> Well:
    """The well without rows, and with as many empty rows on top instead."""
    kept = [row for index, row in enumerate(well) if index not in rows]
    empty = [[None] * COLS for _ in range(len(well) - len(kept))]
    return empty + kept


def score_for(lines: int, level: int) -> int:
    """Points for clearing lines rows at once at level."""
    return 100 * lines * lines * level


def speed_for(level: int) -> float:
    """How many rows a second pieces fall at level."""
    return min(1 + (level - 1) / 2, 10)


def next_from_bag(bag: Sequence[Shape], random: Callable[[], float] = random.random) -> Draw:
    """The next shape, picked at random from the shapes left in bag, and the
    bag without it. An empty bag is filled with all seven shapes first."""
    shapes = bag if len(bag) > 0 else SHAPES
    index = int(random() * len(shapes))
    return Draw(shapes[index], [shape for each, shape in enumerate(shapes) if each != index])
