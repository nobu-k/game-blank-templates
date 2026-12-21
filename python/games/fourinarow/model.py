"""The shapes of Four in a Row's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, NamedTuple

#: Red always begins. Red discs are round, yellow ones square.
Disc = Literal["red", "yellow"]

COLS = 7
ROWS = 6

#: The grid row by row, starting at the top: board[row][col]. Row 0 is the top
#: row and row 5 the bottom one, column 0 is on the left. Each space holds a
#: disc, or None while it's empty.
Board = list[list[Disc | None]]


class Cell(NamedTuple):
    """A position on the board. Column 0 is on the left, row 0 at the top."""

    col: int
    row: int


#: How far one step goes, such as Cell(col=1, row=0) for one to the right.
Direction = Cell

#: The four ways a line can run. The other four (left, up, ...) are the same
#: lines walked from the other end.
DIRECTIONS: tuple[Direction, ...] = (
    Cell(col=1, row=0),
    Cell(col=0, row=1),
    Cell(col=1, row=1),
    Cell(col=1, row=-1),
)


@dataclass(frozen=True)
class Win:
    """Who got four in a row, and where."""

    disc: Disc
    cells: list[Cell]


Level = Literal["easy", "medium", "hard"]
LEVELS: tuple[Level, ...] = ("easy", "medium", "hard")

#: 1: you play red against the computer. 2: two people take turns.
Players = Literal[1, 2]

#: Who red plays against: the computer at one of its levels, or a friend.
Opponent = Literal["easy", "medium", "hard", "friend"]
OPPONENTS: tuple[Opponent, ...] = ("easy", "medium", "hard", "friend")


@dataclass(frozen=True)
class Score:
    """How many games red won, yellow won, and nobody won."""

    red: int = 0
    yellow: int = 0
    draws: int = 0


#: A score for each opponent.
Tally = dict[Opponent, Score]


class LastMove(NamedTuple):
    col: int
    disc: Disc


@dataclass(frozen=True)
class GameState:
    players: Players
    level: Level
    board: Board
    #: The latest disc and its column, or None at the start.
    last_move: LastMove | None
    tally: Tally
