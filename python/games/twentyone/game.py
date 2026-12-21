"""The rules of Twenty-One as small functions, in the order in which the
exercises in learn/twentyone build them up. Each is the solution to one
exercise."""

from __future__ import annotations

import random

from games.twentyone.model import SUITS, Card


def new_deck() -> list[Card]:
    """A new deck: every rank from 1 (ace) to 13 (king) in every suit, 52 cards."""
    deck = []
    for suit in SUITS:
        for rank in range(1, 14):
            deck.append(Card(rank, suit))
    return deck


def card_label(card: Card) -> str:
    """What the corners of a card show: A, 2 to 10, J, Q or K."""
    if card.rank == 1:
        return "A"
    if card.rank == 11:
        return "J"
    if card.rank == 12:
        return "Q"
    if card.rank == 13:
        return "K"
    return str(card.rank)


def shuffle(deck: list[Card], random=random.random) -> list[Card]:
    """A new list with the same cards in a random order: the Fisher-Yates shuffle."""
    result = list(deck)
    for i in range(len(result) - 1, 0, -1):
        j = int(random() * (i + 1))
        result[i], result[j] = result[j], result[i]
    return result


def card_value(card: Card) -> int:
    """What a card is worth: an ace 1, a number card its number, J, Q and K 10."""
    return min(card.rank, 10)


def hand_value(cards: list[Card]) -> int:
    """The total of a hand, where one ace counts 11 if that doesn't take it over 21."""
    total = 0
    for card in cards:
        total += card_value(card)
    has_ace = any(card.rank == 1 for card in cards)
    if has_ace and total + 10 <= 21:
        total += 10
    return total


def is_bust(cards: list[Card]) -> bool:
    """Whether a hand is over 21, which loses."""
    return hand_value(cards) > 21


def is_natural(cards: list[Card]) -> bool:
    """Whether a hand is twenty-one with its first two cards."""
    return len(cards) == 2 and hand_value(cards) == 21


def dealer_should_hit(cards: list[Card]) -> bool:
    """Whether the dealer takes another card: below 17 it must, from 17 on it stands."""
    return hand_value(cards) < 17


def outcome(player: list[Card], dealer: list[Card]) -> str:
    """How the round ends for you, with your cards and the dealer's:
    'natural', 'win', 'push' or 'lose'."""
    if is_bust(player):
        return "lose"
    if is_natural(player) and not is_natural(dealer):
        return "natural"
    if is_bust(dealer):
        return "win"
    mine = hand_value(player)
    theirs = hand_value(dealer)
    if mine > theirs:
        return "win"
    if mine < theirs:
        return "lose"
    return "push"


def payout(bet: int, result: str) -> int:
    """The chips a round wins, or loses when below 0. A natural pays 3 to 2,
    rounded down to whole chips."""
    if result == "natural":
        return bet * 3 // 2
    if result == "win":
        return bet
    if result == "lose":
        return -bet
    return 0
