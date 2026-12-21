"""Cards written as text, such as 'A♠ 10♥ K♦', for checks, tests and the line
under the table."""

from __future__ import annotations

from games.twentyone.model import SUITS, Card

SUIT_SYMBOLS = {"spades": "♠", "hearts": "♥", "diamonds": "♦", "clubs": "♣"}
LABELS = ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"]


def cards_from(text: str) -> list[Card]:
    """Cards from text such as 'A♠ 10♥ K♦'."""
    cards = []
    for word in text.split():
        label, symbol = word[:-1], word[-1]
        suits = [suit for suit in SUITS if SUIT_SYMBOLS[suit] == symbol]
        if label not in LABELS or not suits:
            raise ValueError(f"Not a card: {word}")
        cards.append(Card(LABELS.index(label) + 1, suits[0]))
    return cards


def describe_card(card) -> str:
    """A card as text, such as 'Q♥'. Anything else as Python writes it, so odd results still show."""
    rank = getattr(card, "rank", None)
    suit = getattr(card, "suit", None)
    if isinstance(card, Card) and isinstance(rank, int) and 1 <= rank <= 13 and suit in SUIT_SYMBOLS:
        return LABELS[rank - 1] + SUIT_SYMBOLS[suit]
    return repr(card)


def describe_cards(cards) -> str:
    if not isinstance(cards, (list, tuple)):
        return repr(cards)
    return " ".join(describe_card(card) for card in cards) if cards else "no cards"


def sort_cards(cards) -> list:
    """Cards in deck order: by suit as in SUITS, then by rank. Odd values last."""

    def order(card) -> float:
        rank = getattr(card, "rank", None)
        suit = getattr(card, "suit", None)
        if isinstance(rank, int) and suit in SUITS:
            return SUITS.index(suit) * 100 + rank
        return float("inf")

    return sorted(cards, key=order)
