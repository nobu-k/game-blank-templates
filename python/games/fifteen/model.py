"""The shapes of the 15 Puzzle's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import NamedTuple

#: How many tiles wide the puzzle is: 3 makes the 8 Puzzle, 4 the 15 Puzzle.
SIZES = (3, 4)

#: How many random slides mix up a new puzzle.
SHUFFLE_MOVES = {3: 200, 4: 600}

#: The tiles from left to right, row by row from the top. The gap is a 0, so
#: the solved 8 Puzzle is [1, 2, 3, 4, 5, 6, 7, 8, 0].
Tiles = list[int]


class Cell(NamedTuple):
    """A place in the frame. Row 0 is at the top, column 0 on the left."""

    row: int
    col: int


class Direction(NamedTuple):
    """Which way an arrow key points, as a step in rows and columns: left is
    Direction(row=0, col=-1), down is Direction(row=1, col=0)."""

    row: int
    col: int


@dataclass(frozen=True)
class GameState:
    size: int
    #: The tiles as this game began, for Restart.
    start: Tiles
    tiles: Tiles
    #: The tiles before the last move, to say what it did.
    previous: Tiles | None
    #: Every tile that slid counts as one move.
    moves: int
    #: When the first move was made, in seconds on the game's clock.
    started_at: float | None
    solved_at: float | None
    #: A puzzle that began solved can't set a best.
    started_solved: bool
    #: The fewest moves for each size, or None before the first solve.
    best: dict[int, int | None]
    #: Whether solving this game set a new best.
    is_record: bool
