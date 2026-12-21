"""
Step 8: notice the end of the game

Return True when every card has been found, and False while any card is
still 'down' or 'up'. On True the game is over and shows how many turns
you took.

Right now the game never ends: even with every pair found, it waits for
more.
"""

from games.memory.model import Cards
from learn.memory.step06_pairs_found import pairs_found


def is_won(cards: Cards) -> bool:
    # TODO: replace this line.
    return False
