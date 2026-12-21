"""The shapes of Dots and Boxes' data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, NamedTuple

#: Boxes in a row and in a column: 3 x 3, 4 x 4 or 5 x 5.
SIZES: tuple[int, ...] = (3, 4, 5)

#: Blue begins. With 1 player, you are blue and the computer is red.
Player = Literal["blue", "red"]
PLAYERS: tuple[Player, ...] = ("blue", "red")


class Point(NamedTuple):
    """A place on the board, measured in boxes. The top left dot is at
    Point(x=0, y=0), the dot to its right at Point(x=1, y=0), and the middle
    of the top left box at Point(x=0.5, y=0.5)."""

    x: float
    y: float


class Line(NamedTuple):
    """A line between two neighboring dots. It starts at the dot in column
    col and row row (both counted from 0 at the top left) and goes 'across'
    to the dot on its right, or 'down' to the dot below."""

    dir: Literal["across", "down"]
    col: int
    row: int


class Box(NamedTuple):
    """A box, by the column and row of its top left dot."""

    col: int
    row: int


#: Who owns each box, row by row from the top: owners[row][col]. None while
#: nobody does.
Owners = list[list[Player | None]]


class Scores(NamedTuple):
    """How many boxes each player owns."""

    blue: int
    red: int


@dataclass(frozen=True)
class GameState:
    """One game in play."""

    #: Boxes in a row and in a column.
    size: int
    #: Every line drawn so far, oldest first.
    lines: list[Line]
    owners: Owners
    #: Whose turn it is.
    turn: Player


Level = Literal["easy", "medium"]
LEVELS: tuple[Level, ...] = ("easy", "medium")

#: 1: you play blue against the computer. 2: two people take turns.
Players = Literal[1, 2]


class Move(NamedTuple):
    """A line that was drawn, who drew it, and how many boxes it took."""

    line: Line
    player: Player
    taken: int


@dataclass(frozen=True)
class Match:
    """What the game keeps track of: the options, the game, and how it got there."""

    players: Players
    level: Level
    size: int
    game: GameState
    #: Every line of this game, oldest first.
    moves: tuple[Move, ...] = ()
