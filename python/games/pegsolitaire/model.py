"""The shapes of Peg Solitaire's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import NamedTuple

#: The board is drawn on a square grid of this many columns and rows.
SIZE = 7


class Cell(NamedTuple):
    """A position on the board. Column 0 is on the left, row 0 at the top."""

    col: int
    row: int


#: Rows from top to bottom, each a list of holes from left to right: True for
#: a hole with a peg in it. So a hole is found at board[row][col]. The corners
#: of the grid are not part of the board, and are always False.
Board = list[list[bool]]

#: The hole in the middle of the board: empty at the start, best at the end.
CENTER = Cell(3, 3)


@dataclass(frozen=True)
class GameState:
    #: Every board of this game, oldest first. The last one is in play.
    history: tuple[Board, ...]
    #: The peg picked to jump with, or None when none is.
    picked: Cell | None
    #: The fewest pegs ever left at the end of a game. None until one ends.
    best: int | None
    #: Whether this game just ended with fewer pegs left than ever before.
    is_record: bool
