"""The shapes of Falling Blocks' data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, NamedTuple, Sequence

#: The well is 10 columns wide and 20 rows deep.
COLS = 10
ROWS = 20


class Cell(NamedTuple):
    """A position in the well, or in a piece's box. Column 0 is on the left,
    and row 0 at the top, so rows count down the screen."""

    col: int
    row: int


#: The seven shapes of four blocks, named after the letters they look like.
Shape = Literal["I", "O", "T", "S", "Z", "J", "L"]

SHAPES: tuple[Shape, ...] = ("I", "O", "T", "S", "Z", "J", "L")

#: Each shape's four blocks as it first appears, in a square box with its top
#: left corner at Cell(col=0, row=0):
#:
#:     I . . . .   O # #   T . # .   S . # #   Z # # .   J # . .   L . . #
#:       # # # #     # #     # # #     # # .     . # #     # # #     # # #
#:       . . . .             . . .     . . .     . . .     . . .     . . .
#:       . . . .
BLOCKS: dict[Shape, tuple[Cell, ...]] = {
    "I": (Cell(0, 1), Cell(1, 1), Cell(2, 1), Cell(3, 1)),
    "O": (Cell(0, 0), Cell(1, 0), Cell(0, 1), Cell(1, 1)),
    "T": (Cell(1, 0), Cell(0, 1), Cell(1, 1), Cell(2, 1)),
    "S": (Cell(1, 0), Cell(2, 0), Cell(0, 1), Cell(1, 1)),
    "Z": (Cell(0, 0), Cell(1, 0), Cell(1, 1), Cell(2, 1)),
    "J": (Cell(0, 0), Cell(0, 1), Cell(1, 1), Cell(2, 1)),
    "L": (Cell(2, 0), Cell(0, 1), Cell(1, 1), Cell(2, 1)),
}

#: How many cells wide and high each shape's box is. A piece turns in it.
BOX_SIZES: dict[Shape, int] = {"I": 4, "O": 2, "T": 3, "S": 3, "Z": 3, "J": 3, "L": 3}


@dataclass(frozen=True)
class Piece:
    """A piece: its blocks in its box, and where in the well the box is."""

    shape: Shape
    #: Where the four blocks are in the box, which changes as the piece turns.
    blocks: Sequence[Cell]
    #: The column of the box's left edge in the well.
    col: int
    #: The row of the box's top edge in the well.
    row: int


#: One square of the well: the shape of the block that landed there, or None.
Square = Shape | None

#: The well, row by row from the top, so well[row][col] is one square.
Well = list[list[Square]]


class Draw(NamedTuple):
    """What next_from_bag returns: the shape to play, and what's left in the bag."""

    shape: Shape
    bag: Sequence[Shape]


#: How long a piece can lie on something before it locks, in seconds.
LOCK_SECONDS = 0.5

#: How long full rows flash before they disappear, in seconds.
CLEAR_SECONDS = 0.3

#: Every this many rows cleared, the level goes up.
ROWS_PER_LEVEL = 10

#: - ready: waiting for the first key press
#: - playing: pieces fall
#: - paused: stopped, and can go on
#: - over: a new piece didn't fit in the well
Status = Literal["ready", "playing", "paused", "over"]


@dataclass(frozen=True)
class Clear:
    """What the last piece that landed did, for the line under the well."""

    lines: int
    points: int
    #: The level it reached, if it went up.
    level: int | None = None


@dataclass(frozen=True)
class GameState:
    well: Well
    #: The piece that falls. None while full rows flash.
    piece: Piece | None
    #: The shape that comes after this piece.
    next: Shape
    #: The shapes not yet played in this round of seven.
    bag: Sequence[Shape]
    #: The rows that flash before they go. Empty most of the time.
    clearing: Sequence[int]
    score: int
    #: How many rows have been cleared. The level goes up every ten.
    lines: int
    best: int
    status: Status
    #: Seconds since the piece last fell a row, or since full rows started to flash.
    wait: float
    #: Whether this game ended with a new best score.
    is_record: bool
    last_clear: Clear | None = None
