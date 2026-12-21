"""The shapes of SameGame's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import NamedTuple

COLS = 15
ROWS = 10
CLEAR_BONUS = 1000
COLOR_COUNTS = (3, 4, 5)


@dataclass(frozen=True)
class Tile:
    id: int
    #: 0 is red, 1 yellow, 2 blue, 3 green and 4 purple.
    color: int


class Cell(NamedTuple):
    """A position on the board. Column 0 is on the left, row 0 at the bottom."""

    col: int
    row: int


#: Tiles from bottom to top: column[0] lies on the floor.
Column = list[Tile]
#: Columns from left to right, so a tile is found at board[col][row].
Board = list[Column]


@dataclass(frozen=True)
class Turn:
    board: Board
    score: int
    #: Whether this turn ended the game with a new best score.
    is_record: bool


@dataclass(frozen=True)
class GameState:
    colors: int
    best: dict[int, int]
    #: Every earlier turn, oldest first.
    past: tuple[Turn, ...]
    present: Turn
