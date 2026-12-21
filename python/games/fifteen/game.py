"""The logic of the 15 Puzzle as small functions, in the order in which the
exercises in learn/fifteen/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from typing import Callable

from games.fifteen.model import Cell, Direction, Tiles


def cell_of(index: int, size: int) -> Cell:
    """The row and column of the place index in a puzzle size tiles wide."""
    return Cell(row=index // size, col=index % size)


def find_gap(tiles: Tiles) -> int:
    """The index of the gap, which the list stores as a 0."""
    return tiles.index(0)


def slide(tiles: Tiles, index: int) -> Tiles:
    """The tiles with the one at index and the gap swapped, wherever they are."""
    gap = find_gap(tiles)
    result = list(tiles)
    result[gap] = tiles[index]
    result[index] = 0
    return result


def can_slide(tiles: Tiles, index: int, size: int) -> bool:
    """Whether the tile at index is right next to the gap, not diagonally."""
    tile = cell_of(index, size)
    gap = cell_of(find_gap(tiles), size)
    return abs(tile.row - gap.row) + abs(tile.col - gap.col) == 1


def format_time(seconds: int) -> str:
    """Whole seconds as minutes and seconds, such as 1:05."""
    return f"{seconds // 60}:{seconds % 60:02}"


def is_solved(tiles: Tiles) -> bool:
    """Whether the tiles are in order: 1 first, and the gap last."""
    for index in range(len(tiles) - 1):
        if tiles[index] != index + 1:
            return False
    return True


def shuffle(tiles: Tiles, moves: int, size: int, random: Callable[[], float] = random.random) -> Tiles:
    """The tiles after moves random slides. Every slide can be undone, so the
    puzzle can always be solved."""
    result = tiles
    for _ in range(moves):
        choices = [index for index in range(len(result)) if can_slide(result, index, size)]
        result = slide(result, choices[int(random() * len(choices))])
    return result


def tile_for_arrow(tiles: Tiles, direction: Direction, size: int) -> int | None:
    """The index of the tile that an arrow key slides into the gap: the one on
    the other side of the gap from where the arrow points. None if there is none."""
    gap = cell_of(find_gap(tiles), size)
    row = gap.row - direction.row
    col = gap.col - direction.col
    if not (0 <= row < size and 0 <= col < size):
        return None
    return row * size + col


def slide_line(tiles: Tiles, index: int, size: int) -> Tiles:
    """The tiles after a click on the one at index. If it's in the gap's row or
    column, it slides towards the gap along with every tile in between."""
    gap = cell_of(find_gap(tiles), size)
    tile = cell_of(index, size)
    if gap.row != tile.row and gap.col != tile.col:
        return tiles
    direction = Direction(
        row=max(-1, min(1, gap.row - tile.row)),
        col=max(-1, min(1, gap.col - tile.col)),
    )
    distance = abs(gap.row - tile.row) + abs(gap.col - tile.col)
    result = tiles
    for _ in range(distance):
        result = slide(result, tile_for_arrow(result, direction, size))
    return result
