"""The shapes of Sudoku's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import NamedTuple

LEVELS = ("easy", "medium", "hard")
LEVEL_NAMES = {"easy": "Easy", "medium": "Medium", "hard": "Hard"}

#: The 81 cells row by row, from the top left corner: cell 0 is the top left
#: one, cell 8 the top right one and cell 80 the bottom right one. Each holds a
#: digit from 1 to 9, or 0 if it's empty.
Grid = list[int]

#: The pencil marks in one cell: the digits the player thinks might go there.
Marks = list[int]


class Position(NamedTuple):
    """Where the player is on the grid. Row 0 is at the top, column 0 on the left."""

    row: int
    col: int


class Single(NamedTuple):
    """A digit that has to go in a cell, because it's the only one that fits there."""

    cell: int
    digit: int


#: The kinds of Notice.
HINT, WRONG, STUCK, GIVEN, FILLED, NO_SOLUTION = "hint", "wrong", "stuck", "given", "filled", "no solution"


@dataclass(frozen=True)
class Notice:
    """What the last action did, when the line under the grid should say so."""

    #: HINT, WRONG, STUCK, GIVEN, FILLED or NO_SOLUTION.
    kind: str
    #: The cell a HINT filled in or a WRONG one points at.
    cell: int = 0
    #: The digit a HINT filled in.
    digit: int = 0


@dataclass(frozen=True)
class GameState:
    #: One of LEVELS.
    level: str
    #: Which puzzle of the level this is: its index in PUZZLES[level].
    number: int
    #: The digits the puzzle came with, which can't change.
    givens: Grid
    solution: Grid
    #: The givens and the player's digits.
    grid: Grid
    #: The pencil marks of every cell. They show only while the cell is empty.
    marks: list[Marks]
    selected: Position | None
    #: Whether typing a digit pencils it in rather than writing it.
    pencil: bool
    hints: int
    #: When the game began and ended, in seconds.
    started_at: float
    ended_at: float | None
    #: The solver's grid once the player gives up.
    shown: Grid | None
    #: The fastest solve for each level, in whole seconds. A level without one isn't in it.
    best: dict[str, int]
    #: Whether solving this game set a new best.
    is_record: bool
    notice: Notice | None
