"""The shapes of Checkers' data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, NamedTuple, Optional

#: The board has SIZE rows and SIZE columns.
SIZE = 8

#: Yellow plays solid pieces from the bottom of the board, and moves first.
#: Blue plays rings from the top.
Player = Literal["yellow", "blue"]
PLAYERS: tuple[Player, ...] = ("yellow", "blue")


class Piece(NamedTuple):
    """A piece on the board. A king can move backwards too."""

    player: Player
    is_king: bool


#: What a square holds: a piece, or None while it's empty.
Square = Optional[Piece]

#: Rows from top to bottom, each a list of squares from left to right, so the
#: square at a cell is board[row][col].
Board = list[list[Square]]


class Cell(NamedTuple):
    """A position on the board. Column 0 is on the left, row 0 at the top.
    They can be negative or too big: then the cell is off the board."""

    col: int
    row: int


class Direction(NamedTuple):
    """One diagonal step across the board: how many columns to the right and
    how many rows down it goes. Direction(col=1, row=-1) is up and to the right."""

    col: int
    row: int


class Move(NamedTuple):
    """One move of one piece, from a square to another. A jump also takes the
    piece it jumps over: captured is where that piece stands, or None for a
    move without a jump. (from_ has a _ because Python keeps the word from.)"""

    from_: Cell
    to: Cell
    captured: Optional[Cell]


#: How many pieces each player has on the board, such as {'yellow': 12, 'blue': 12}.
PieceCounts = dict[str, int]

Level = Literal["easy", "medium"]
LEVELS: tuple[Level, ...] = ("easy", "medium")

#: 1: you play yellow against the computer. 2: two people take turns.
Players = Literal[1, 2]

#: After this many turns in a row in which nobody captures and only kings
#: move, the game is a draw.
DRAW_TURNS = 40


@dataclass(frozen=True)
class LastMove:
    """A move that was made, with what it did, so it can be shown."""

    player: Player
    move: Move
    #: The piece the move took, as it was.
    taken: Piece | None
    #: Whether the piece became a king on this move.
    crowned: bool
    #: Counts the moves of the game, so each one gets a fresh animation.
    count: int


@dataclass(frozen=True)
class GameState:
    players: Players
    level: Level
    board: Board
    #: Whose turn it is.
    turn: Player
    #: The piece that has just jumped and must keep jumping, if any.
    chain: Cell | None
    #: The piece picked up to move, if any.
    picked: Cell | None
    last_move: LastMove | None
    #: Turns in a row without a capture, in which only kings moved.
    quiet_turns: int
