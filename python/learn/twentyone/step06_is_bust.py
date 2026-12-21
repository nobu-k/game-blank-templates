"""
Step 6: go bust

A hand over 21 is bust, and loses. Right now this always says no, so you
can go on hitting with 30.

Return True if the total of cards is more than 21, and False if not.
Use your hand_value.
"""

from games.twentyone.model import Card
from learn.twentyone.step05_hand_value import hand_value


def is_bust(cards: list[Card]) -> bool:
    # TODO: replace this line.
    return False
