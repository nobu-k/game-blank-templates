"""The shapes of Memory's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, NamedTuple

#: Cards in a row and in a column. 4 x 4 makes 8 pairs, and 6 x 6 makes 18.
SIZES = (4, 6)

#: How long two cards stay face up before the turn ends, in seconds.
PAIR_PAUSE = 0.8
MISS_PAUSE = 1.1

#: 'down': face down. 'up': face up during a turn. 'found': part of a pair
#: that was found, so face up for the rest of the game.
Status = Literal["down", "up", "found"]


@dataclass(frozen=True)
class Card:
    #: Two cards with the same picture make a pair. pictures.py draws them.
    picture: int
    status: Status


#: The cards row by row, top left first, so a card is at cards[row * size + col].
Cards = list[Card]


class Move(NamedTuple):
    """One step of the keyboard cursor: Move(col=1, row=0) is one card to the right."""

    col: int
    row: int


@dataclass(frozen=True)
class GameState:
    size: int
    cards: Cards
    #: How many cards have been turned over in this game.
    flips: int
    #: For each size, the fewest turns a game was won in, or None before the first win.
    best: dict[int, int | None]
    #: Whether this game was won with a new best score.
    is_record: bool
