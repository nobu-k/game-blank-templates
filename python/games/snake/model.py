"""The shapes of Snake's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, NamedTuple

COLS = 20
ROWS = 15


class Cell(NamedTuple):
    """A position on the board. Column 0 is on the left, row 0 at the top."""

    col: int
    row: int


Direction = Literal["up", "down", "left", "right"]

#: The cells the snake is on, head first and tail last.
Snake = list[Cell]

#: Where every game starts: in the middle row, heading right.
START_SNAKE: tuple[Cell, ...] = (Cell(5, 7), Cell(4, 7), Cell(3, 7))
START_DIRECTION: Direction = "right"

#: How many key presses can wait for the snake's next moves.
MAX_TURNS = 3

#: - ready: waiting for the first key press
#: - playing: moving
#: - paused: stopped, and can go on
#: - over: ended, see `ending`
Status = Literal["ready", "playing", "paused", "over"]

#: Why a game ended: the snake hit a wall or itself, or it fills the board.
Ending = Literal["wall", "self", "full"]


@dataclass(frozen=True)
class GameState:
    snake: Snake
    #: The way the snake went on its last move.
    direction: Direction
    #: Turns asked for that the snake hasn't made yet, oldest first.
    turns: tuple[Direction, ...]
    #: Only None when the snake fills the whole board.
    food: Cell | None
    score: int
    best: int
    status: Status
    #: Seconds since the snake last moved.
    wait: float
    #: Whether this game ended with a new best score.
    is_record: bool
    #: Counts the games played, so the screen knows when a new snake starts.
    round: int
    ending: Ending | None = None
