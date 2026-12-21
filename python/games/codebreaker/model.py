"""The shapes of Code Breaker's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal

#: Pegs in a code, and in every guess.
CODE_LENGTH = 4
#: Colors to choose from: 0 is red, 1 yellow, 2 blue, 3 green, 4 purple and 5 white.
COLORS = 6
#: Guesses before the game is lost.
MAX_GUESSES = 10

#: A code or a guess: its color numbers from left to right, such as [0, 2, 2, 5].
Code = list[int]


@dataclass(frozen=True)
class Answer:
    """What the game says about a guess."""

    #: Pegs of a right color in the right place.
    right_place: int
    #: Pegs of a right color in the wrong place.
    wrong_place: int


@dataclass(frozen=True)
class Turn:
    """A guess that was checked, and the game's answer to it."""

    guess: Code
    answer: Answer


#: "gave_up": the player asked to see the code.
Status = Literal["playing", "won", "lost", "gave_up"]


@dataclass(frozen=True)
class GameState:
    #: The hidden code.
    code: Code
    #: Every checked guess, oldest first.
    history: tuple[Turn, ...]
    #: The pegs picked so far for the next guess.
    guess: Code
    status: Status
    #: The fewest guesses a game was won in, or None before the first win.
    best: int | None
    #: Whether this game was won with a new best.
    is_record: bool
    #: Goes up with every new game, so the screen can tell its pegs from the last game's.
    round: int = 0
