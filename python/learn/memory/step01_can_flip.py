"""
Step 1: turn over a card

The cards are a list, in the order you read a page: left to right, then the
next row. Each card has a picture (a number) and a status:

    'down'     face down: you see its back
    'up'       face up, while you look for its partner
    'found'    face up for good: it's half of a pair you found

When you click a card, the game asks this function whether it may turn it
over. Right now the answer is always False, so clicks do nothing.

Return True if the card at index is face down and fewer than two cards are
'up'. Otherwise return False: a card that is already face up can't be turned
over, and a turn is only two cards.
"""

from games.memory.model import Cards


def can_flip(cards: Cards, index: int) -> bool:
    # TODO: replace this line.
    return False
