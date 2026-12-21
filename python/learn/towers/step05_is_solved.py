"""
Step 5: is the tower across?

You win when every disc is on the right peg, pegs[2]:

      |        |        1
      |        |       222        [[], [], [3, 2, 1]]
      |        |      33333

Return whether that's so, in a game with size discs.

Right now this always says no, so the game never ends.
"""

from games.towers.model import Pegs


def is_solved(pegs: Pegs, size: int) -> bool:
    # TODO: replace this line.
    return False
