"""The shapes of Tic-Tac-Toe's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal

Mark = Literal["X", "O"]

#: The nine squares row by row, starting at the top left, so board[4] is the
#: center. Each square holds a mark, or None while it's empty.
Board = list[Mark | None]

#: The numbers of three squares in a row, a column or a diagonal.
Line = tuple[int, int, int]

#: Every way to get three in a row.
LINES: tuple[Line, ...] = (
    (0, 1, 2),
    (3, 4, 5),
    (6, 7, 8),
    (0, 3, 6),
    (1, 4, 7),
    (2, 5, 8),
    (0, 4, 8),
    (2, 4, 6),
)

Level = Literal["easy", "medium", "hard"]
LEVELS: tuple[Level, ...] = ("easy", "medium", "hard")

#: 1: you play X against the computer. 2: two people take turns.
Players = Literal[1, 2]

#: Who X plays against: the computer at one of its levels, or a friend.
Opponent = Literal["easy", "medium", "hard", "friend"]
OPPONENTS: tuple[Opponent, ...] = ("easy", "medium", "hard", "friend")


@dataclass(frozen=True)
class Score:
    """How many games X won, O won, and nobody won."""

    x: int = 0
    o: int = 0
    draws: int = 0


#: A score for each opponent.
Tally = dict[Opponent, Score]


@dataclass(frozen=True)
class GameState:
    players: Players
    level: Level
    board: Board
    #: The square that got the latest mark, or None at the start.
    last_move: int | None
    tally: Tally
