"""The shapes of Lights Out's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import NamedTuple

#: The board sizes to choose from: 3 × 3, 4 × 4 and the classic 5 × 5.
SIZES = (3, 4, 5)
DEFAULT_SIZE = 5

#: How many random presses on a dark board make a new puzzle.
PUZZLE_PRESSES = {3: 6, 4: 8, 5: 10}


class Cell(NamedTuple):
    """A position on the board. Column 0 is on the left, row 0 at the top."""

    col: int
    row: int


#: Rows from top to bottom, each a list of lights from left to right: True
#: for a light that is on. So a light is found at board[row][col].
Board = list[list[bool]]


@dataclass(frozen=True)
class Hint:
    #: The marked lights that haven't been pressed yet.
    cells: tuple[Cell, ...]
    #: Whether only the bottom row was lit, so the marks are in the top row.
    is_top_row: bool


@dataclass(frozen=True)
class GameState:
    size: int
    #: The fewest presses that solved a puzzle of each size, once there is one.
    best: dict[int, int]
    #: The puzzle as it was dealt, for Restart.
    start: Board
    board: Board
    presses: int
    #: What the Hint button marked, or None when nothing is marked.
    hint: Hint | None
    #: Whether the board was just solved in fewer presses than ever before.
    is_record: bool
