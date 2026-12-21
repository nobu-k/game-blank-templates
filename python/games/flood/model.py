"""The shapes of Flood's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import NamedTuple

#: How many colors there are: 0 red, 1 yellow, 2 blue, 3 green, 4 purple and 5 white.
COLORS = 6

#: Squares across and down on the small, medium and large boards.
SIZES = (10, 14, 18)
DEFAULT_SIZE = 14
SIZE_NAMES = {10: "Small", 14: "Medium", 18: "Large"}

#: The most moves a board of each size may take.
MOVE_LIMITS = {10: 19, 14: 25, 18: 32}


class Cell(NamedTuple):
    """A position on the board. Column 0 is on the left, row 0 at the top."""

    col: int
    row: int


#: Rows from top to bottom, each a list of colors from left to right. So the
#: color of a square is found at board[row][col].
Board = list[list[int]]

#: Where the player's region starts: the top-left square.
CORNER = Cell(0, 0)


@dataclass(frozen=True)
class LastMove:
    """What the last move did, for the line under the board."""

    color: int
    #: How many squares joined the region.
    gained: int


@dataclass(frozen=True)
class GameState:
    size: int
    #: The fewest moves that filled a board of each size, once there is one.
    best: dict[int, int]
    #: The board as it was dealt, for Restart.
    start: Board
    board: Board
    moves: int
    #: The color the Hint button suggests, or None when it wasn't pressed.
    hint: int | None
    last: LastMove | None
    #: Whether the board was just filled in fewer moves than ever before.
    is_record: bool
