"""
Step 8: the end

The game is over as soon as all six pits on one side are empty, on
either side. Return True then, and False while both players still have
stones in their pits. The stores don't count.

Right now this always says False. So when one side runs out, the game
goes on, and gets stuck when that player has to sow.
"""

from games.mancala.model import Board
from learn.mancala.step01_pits_of import pits_of


def is_over(board: Board) -> bool:
    # TODO: replace this line.
    return False
