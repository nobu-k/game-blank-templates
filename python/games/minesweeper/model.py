"""The shapes of Minesweeper's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import NamedTuple

MAX_SECONDS = 999


@dataclass(frozen=True)
class Square:
    """One square of the board."""

    is_mine: bool = False
    is_revealed: bool = False
    is_flagged: bool = False


class Cell(NamedTuple):
    """A position on the board. Column 0 is on the left, row 0 at the top."""

    col: int
    row: int


#: Rows from top to bottom, each a list of squares from left to right, so the
#: square at a cell is board[row][col]. Boards are square: as many rows as columns.
Board = list[list[Square]]


@dataclass(frozen=True)
class Level:
    id: str
    name: str
    size: int
    mines: int


LEVELS = (
    Level("beginner", "Beginner", 9, 10),
    Level("intermediate", "Intermediate", 16, 40),
)

#: Before the first click, during the game, and after it.
READY, PLAYING, WON, LOST = "ready", "playing", "won", "lost"


@dataclass(frozen=True)
class GameState:
    #: The id of a level in LEVELS.
    level: str
    board: Board
    #: READY, PLAYING, WON or LOST.
    phase: str
    #: Picks the random numbers that place the mines on the first click.
    seed: int
    #: When the first square was revealed and when the game ended, in seconds.
    started_at: float | None
    ended_at: float | None
    #: The mines that were set off, if the game was lost.
    exploded: tuple[Cell, ...]
    #: The best time in seconds for each level that has been won.
    best: dict[str, int]
    #: Whether this game was won with a new best time.
    is_record: bool
