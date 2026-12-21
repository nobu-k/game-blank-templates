"""
Step 8: play the dealer's hand

When you stand, the dealer turns over the hidden card and then must follow
a fixed rule: take another card while the total is under 17, and stand on
17 or more. The game asks this function before each card. Right now it
always says no, so the dealer never draws.

Return True if the dealer must take another card: if the total of cards
is less than 17.
"""

from games.twentyone.model import Card
from learn.twentyone.step05_hand_value import hand_value


def dealer_should_hit(cards: list[Card]) -> bool:
    # TODO: replace this line.
    return False
