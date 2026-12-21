"""
Step 3: move a disc

Return new pegs, on which the top disc of peg from_ has moved on top of
peg to. (from is a word Python keeps for itself, so the name has an _.)
For instance, move(pegs, 0, 1) does this:

     222       |        |                    |        |        |
    33333      |        1         --->     33333     222       1

    [[3, 2], [], [1]]             --->     [[3], [2], [1]]

Don't worry yet about whether the move is allowed: that's the next step.

Don't change pegs or the lists in it: make new lists. Whoever calls move
may still need the old pegs, and changing them behind their back causes
trouble.

Right now this returns the pegs as they are, so a disc you drop on
another peg falls back on its own.
"""

from games.towers.model import Pegs
from learn.towers.step02_top_disc import top_disc


def move(pegs: Pegs, from_: int, to: int) -> Pegs:
    # TODO: replace this line.
    return pegs
