"""The shapes of Nonogram's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, NamedTuple

#: What a square holds: nothing yet, a filled square, or a cross: "this one
#: stays empty".
Mark = Literal["empty", "filled", "crossed"]

#: The squares of one row from left to right, or of one column from the top.
Line = list[Mark]

#: Rows from top to bottom, each a list of marks from left to right, so the
#: mark at a cell is grid[row][col]. Grids are square.
Grid = list[Line]


class Cell(NamedTuple):
    """A square on the grid. Column 0 is on the left, row 0 at the top."""

    col: int
    row: int


#: The lengths of the runs of filled squares in a line, in order, as the
#: numbers beside a row or above a column show them. A line with no filled
#: squares has none, and shows a 0.
Clue = list[int]


@dataclass(frozen=True)
class Clues:
    #: One clue for each row, from the top.
    rows: list[Clue]
    #: One clue for each column, from the left.
    columns: list[Clue]


SIZES = (5, 10)
DEFAULT_SIZE = 5

#: How likely each square of a Random puzzle is to be filled.
FILL_CHANCE = 0.6

#: A hand-made picture, or one made of random squares.
Kind = Literal["picture", "random"]
KINDS: tuple[Kind, ...] = ("picture", "random")

#: The color a solved picture shows in.
PictureColor = Literal["red", "yellow", "blue", "green", "purple"]
PICTURE_COLORS: tuple[PictureColor, ...] = ("red", "yellow", "blue", "green", "purple")


@dataclass(frozen=True)
class Picture:
    #: What it shows, as in "It’s a heart".
    name: str
    color: PictureColor
    #: Filled and empty squares only.
    grid: Grid


#: What a click does: fill squares, or cross them out.
Tool = Literal["fill", "cross"]


@dataclass(frozen=True)
class Stroke:
    """A click or drag that is still going on."""

    #: Where it began, and the square it has reached.
    start: Cell
    to: Cell
    #: The mark the first square had, and the one it got. The stroke gives the
    #: new mark to the squares on its line that had the same one as the first.
    was: Mark
    mark: Mark
    #: The grid before the stroke began.
    before: Grid


#: How many random pictures to try for one that needs no guessing.
RANDOM_TRIES = 40

#: The clock stops at 99:59.
MAX_SECONDS = 99 * 60 + 59


@dataclass(frozen=True)
class GameState:
    size: int
    kind: Kind
    #: Which picture of PICTURES[size] this is, or None for a random one.
    number: int | None
    #: What the picture shows, or None for a random one.
    name: str | None
    color: PictureColor
    clues: Clues
    #: The player's marks.
    grid: Grid
    #: The grid before each earlier stroke, oldest first, for Undo.
    past: tuple[Grid, ...]
    stroke: Stroke | None
    #: When the first mark was made and when the puzzle was solved, in seconds.
    started_at: float | None
    ended_at: float | None
    #: The fastest solve for each size, in whole seconds. A size without one isn't in it.
    best: dict[int, int]
    #: Whether solving this puzzle set a new best time.
    is_record: bool
