"""The shapes of Echo's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal

#: One of the four pads, by its number:
#:
#:     0  1
#:     2  3
Pad = int

#: Pads in the order they light up or were pressed, first to last.
Sequence = list[Pad]

PAD_COUNT = 4

#: The part of its turn in the playback that a pad is lit: the first three
#: quarters. The last quarter is dark, so the same pad twice blinks twice.
LIT_PART = 0.75

#: Seconds a pad stays lit after a press.
FLASH_SECONDS = 0.22

#: Seconds of quiet before the playback starts in a new game.
START_PAUSE = 0.7

#: Seconds between the last press of a round and the next playback.
ROUND_PAUSE = 1.0

#: - ready: waiting for Start. Pressing a pad only plays it.
#: - showing: the game plays the sequence, and presses don't count.
#: - repeating: the player presses the pads.
#: - paused: stopped. Going on plays the sequence again from its start.
#: - over: a wrong pad ended the game.
Status = Literal["ready", "showing", "repeating", "paused", "over"]


@dataclass(frozen=True)
class Flash:
    """A pad lit by a press, for `seconds` more."""

    pad: Pad
    seconds: float


@dataclass(frozen=True)
class GameState:
    #: The pads the game shows this round. Round 1 has one.
    sequence: tuple[Pad, ...]
    #: The pads pressed this round.
    presses: tuple[Pad, ...]
    status: Status
    #: While showing: the seconds since the playback began. Below 0 during the
    #: pause before it.
    clock: float
    flash: Flash | None
    #: The longest sequence repeated in this game.
    score: int
    best: int
    #: Whether this game ended with a new best score.
    is_record: bool
    #: Counts every press, so two quick presses of one pad are two flashes.
    press_count: int
    #: Counts the games played.
    game: int
