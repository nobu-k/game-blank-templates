"""The shapes of Twenty-One's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal

SUITS = ("spades", "hearts", "diamonds", "clubs")

Suit = Literal["spades", "hearts", "diamonds", "clubs"]


@dataclass(frozen=True)
class Card:
    """A playing card. rank is 1 for an ace, 2 to 10 for the number cards, and
    11, 12 and 13 for a jack, a queen and a king."""

    rank: int
    suit: str


#: The cards of you or the dealer, in the order they were dealt.
Hand = list[Card]

#: How a round ended for you. 'natural' is a win with twenty-one in your first
#: two cards, which pays more than a plain 'win'. 'push' is a tie.
Outcome = Literal["natural", "win", "push", "lose"]

#: 'ready': waiting for a deal, before the first round or after one ended.
#: 'player': your turn: hit or stand.
#: 'dealer': the dealer's turn: drawing one card at a time.
Phase = Literal["ready", "player", "dealer"]


@dataclass(frozen=True)
class GameState:
    chips: int
    #: What the next or current round is played for.
    bet: int
    #: The bet you picked. bet goes down to what you can pay, and back up when you can.
    picked_bet: int
    #: The cards still to deal, the top card first.
    deck: list[Card]
    player: list[Card]
    dealer: list[Card]
    phase: str
    #: How the last round ended, or None before the first one and during a round.
    result: str | None
    #: The chips the last round won, or lost when below 0.
    won: int
    #: The most chips in this game.
    peak: int
    #: The most chips in any game, which the app saves.
    best: int
    #: best when this game started, to tell whether it set a new one.
    best_before: int
    #: Goes up with every deal, so the app can tell this round's cards from the last one's.
    round: int


START_CHIPS = 100
BETS = (5, 10, 15, 20, 25)
MIN_BET = BETS[0]
DEFAULT_BET = 10

#: How long the dealer waits before each card, in seconds.
DEALER_PAUSE = 0.75
#: The time between two cards of the deal, in seconds.
DEAL_GAP = 0.17
