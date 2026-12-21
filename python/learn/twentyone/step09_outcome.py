"""
Step 9: find out who won

At the end of each round, the game asks this function how it went for you.
Right now every round is a push, a tie, so nobody ever wins.

Return one of four strings:

    'natural'   you win with a natural
    'win'       you win
    'push'      a tie
    'lose'      the dealer wins

Check these in this order, and return as soon as one is true:

  1. If you are bust, you lose, even if the dealer is bust too: you went
     bust first, and the dealer didn't even play.
  2. If you have a natural and the dealer doesn't, it's a 'natural'.
  3. If the dealer is bust, you win.
  4. Otherwise compare the totals: the higher one wins, and the same total
     is a 'push'.

player is your hand and dealer is the dealer's. Your functions from the
steps before do most of the work.
"""

from games.twentyone.model import Card
from learn.twentyone.step05_hand_value import hand_value
from learn.twentyone.step06_is_bust import is_bust
from learn.twentyone.step07_is_natural import is_natural


def outcome(player: list[Card], dealer: list[Card]) -> str:
    # TODO: replace this line.
    return "push"
