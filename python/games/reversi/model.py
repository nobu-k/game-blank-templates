"""The shapes of Reversi's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, NamedTuple

#: The board has SIZE rows and SIZE columns.
SIZE = 8

#: Yellow plays round discs and goes first. Purple plays rings.
Player = Literal["yellow", "purple"]
PLAYERS: tuple[Player, ...] = ("yellow", "purple")

#: What a square holds: a player's disc, or None while it's empty.
Square = Player | None

#: Rows from top to bottom, each a list of squares from left to right, so the
#: square at a cell is board[row][col].
Board = list[list[Square]]


class Cell(NamedTuple):
    """A position on the board. Column 0 is on the left, row 0 at the top.
    They can be negative or too big: then the cell is off the board."""

    col: int
    row: int


class Direction(NamedTuple):
    """One step across the board: how many columns to the right and how many
    rows down it goes. Direction(col=1, row=0) is one square to the right, and
    Direction(col=0, row=-1) one square up."""

    col: int
    row: int


#: The eight ways to go from a square: up, down, sideways and diagonally.
DIRECTIONS: tuple[Direction, ...] = (
    Direction(0, -1),  # up
    Direction(1, -1),  # up and to the right
    Direction(1, 0),  # right
    Direction(1, 1),  # down and to the right
    Direction(0, 1),  # down
    Direction(-1, 1),  # down and to the left
    Direction(-1, 0),  # left
    Direction(-1, -1),  # up and to the left
)

#: How many discs each player has on the board, such as {'yellow': 2, 'purple': 2}.
DiscCounts = dict[str, int]

Level = Literal["easy", "medium", "hard"]
LEVELS: tuple[Level, ...] = ("easy", "medium", "hard")

#: 1: you play yellow against the computer. 2: two people take turns.
Players = Literal[1, 2]


@dataclass(frozen=True)
class Move:
    """A move that was played, and the discs it flipped."""

    player: Player
    cell: Cell
    flipped: tuple[Cell, ...]


@dataclass(frozen=True)
class GameState:
    players: Players
    level: Level
    board: Board
    #: Whose turn it is, or None once the game is over.
    turn: Player | None
    #: The latest move, or None at the start.
    last_move: Move | None
    #: Who had no move and had to pass right after the latest move, if anyone.
    passed: Player | None
