"""
Step 7: spot a natural

Twenty-one with the first two cards, an ace and a 10, J, Q or K, is a
natural: the best hand there is. Right now this always says no.

Return True if cards are exactly two cards that make 21. Twenty-one
with three or more cards is good, but it is not a natural.

    A♠ K♥       True
    7♠ 7♥ 7♦    False: three cards
    K♠ Q♥       False: 20
"""

from games.twentyone.model import Card
from learn.twentyone.step05_hand_value import hand_value


def is_natural(cards: list[Card]) -> bool:
    # TODO: replace this line.
    return False
