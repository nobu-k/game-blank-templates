"""The shapes of Towers' data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import NamedTuple

#: How many discs a game can have.
SIZES = (3, 4, 5, 6, 7)
DEFAULT_SIZE = 4

#: What the pegs are called on the screen: pegs[0] is the left one.
PEG_NAMES = ("left", "middle", "right")

#: How long Watch takes for each move, in seconds: quicker with more discs.
WATCH_SECONDS = {3: 0.7, 4: 0.55, 5: 0.42, 6: 0.32, 7: 0.24}

#: When a watched disc comes down, as a share of the time for its move.
DROP_AT = 0.4

#: The discs on one peg, from the bottom up, so the last one is on top. A disc
#: is a number, its size: 1 is the smallest. A tower of three discs is [3, 2, 1].
Peg = list[int]
#: The three pegs, from left to right.
Pegs = list[Peg]


class Move(NamedTuple):
    """Taking the top disc off peg number from_ and putting it on peg to."""

    from_: int
    to: int


class Event(NamedTuple):
    """What just happened, for the line under the board and the animations.

    kind is "lifted", "moved", "put_back", "refused", "empty" or "busy" (a peg
    was picked while the board showed the solver's game)."""

    kind: str
    peg: int | None = None
    move: Move | None = None
    #: The disc that moved.
    disc: int = 0
    #: Whether it was dragged there, rather than lifted and dropped.
    is_dragged: bool = False


@dataclass(frozen=True)
class Watch:
    """Watch: the solver's plan, played from the start."""

    plan: tuple
    #: How many moves of the plan have been made.
    done: int = 0
    #: Seconds since the move in hand began, or since the start.
    seconds: float = 0.0
    is_paused: bool = False
    #: None while it plays. Then "solved" or "unsolved" when the plan has run
    #: out, or "refused" when its next move wasn't allowed.
    ending: str | None = None


@dataclass(frozen=True)
class GameState:
    size: int
    pegs: Pegs
    #: The peg whose top disc is lifted, or None.
    lifted: int | None
    moves: int
    #: The fewest moves that took the tower across, for each number of discs.
    best: dict[int, int]
    #: Whether the tower just got across in fewer moves than ever before.
    is_record: bool = False
    last: Event | None = None
    #: The solver's game, while Watch shows it. None in a game of your own.
    watch: Watch | None = None
    #: Counts the games, so that each starts with fresh discs to animate.
    round: int = 0
