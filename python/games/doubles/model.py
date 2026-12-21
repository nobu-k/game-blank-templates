"""The shapes of Doubles' data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, NamedTuple

#: The board is SIZE squares wide and SIZE squares high.
SIZE = 4

#: The tile to make. After it, you can keep going.
TARGET = 1024

#: One row of the board, from left to right. A 0 is an empty square.
Row = list[int]

#: The rows from top to bottom, so the number on a square is board[row][col].
Board = list[Row]

#: The way an arrow key slides the tiles.
Direction = Literal["left", "right", "up", "down"]


class Cell(NamedTuple):
    """A square on the board. Row 0 is at the top, column 0 on the left."""

    row: int
    col: int


class MergedRow(NamedTuple):
    """A row after its tiles have merged, and the points the merges are worth."""

    row: Row
    points: int


class Moved(NamedTuple):
    """A board after a move, and the points the merges are worth."""

    board: Board
    points: int


@dataclass(frozen=True)
class Turn:
    """A board and score as they were after one move."""

    board: Board
    score: int
    #: The way the tiles slid to make this board; None at the start of a game.
    direction: Direction | None
    #: The square where the new tile appeared after the move, if one did.
    added: Cell | None


@dataclass(frozen=True)
class GameState:
    best: int
    #: The best score as this game began, to tell whether it beat it.
    best_before: int
    #: The turn before the last move, for Undo. Only one move can be taken back.
    previous: Turn | None
    present: Turn
    #: Whether the player chose to play on after making the target tile.
    keep_going: bool
    #: An arrow that changed nothing on the present turn, so the board can show that it tried.
    blocked: Direction | None
    #: Whether the last change was an undo, to say so under the board.
    undone: bool
    #: Counts the games, so the board can tell a new game from a move.
    round: int
