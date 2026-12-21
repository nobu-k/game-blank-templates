"""Puzzles as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.fifteen.model import Tiles


def puzzle_from(drawing: str) -> Tiles:
    """Reads a puzzle from a drawing that looks like the screen, one row per
    line, with . for the gap."""
    return [0 if tile == "." else int(tile) for tile in drawing.split()]


def draw(tiles: Tiles, size: int) -> str:
    """Draws a puzzle the way puzzle_from reads it."""
    width = len(str(size * size - 1))
    rows = []
    for start in range(0, len(tiles), size):
        row = tiles[start : start + size]
        rows.append(" ".join(("." if tile == 0 else str(tile)).rjust(width) for tile in row))
    return "\n".join(rows)


def is_complete(tiles: Tiles) -> bool:
    """Whether tiles holds every number from 0 up to its length once."""
    return sorted(tiles) == list(range(len(tiles)))


def is_solvable(tiles: Tiles, size: int) -> bool:
    """Whether slides can put the tiles in order. Half of all orders can't be
    solved: it depends on how many pairs of tiles are the wrong way round, and,
    in puzzles with an even size, on the row of the gap."""
    numbers = [tile for tile in tiles if tile != 0]
    swapped = sum(1 for index, tile in enumerate(numbers) for later in numbers[index + 1 :] if later < tile)
    if size % 2 == 1:
        return swapped % 2 == 0
    gap_row = tiles.index(0) // size
    return (swapped + gap_row) % 2 == 1
