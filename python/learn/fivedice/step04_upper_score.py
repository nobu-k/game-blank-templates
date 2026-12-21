"""
Step 4: score Ones to Sixes

The top half of the sheet has a row for each face. Ones scores the dice
that show 1, added up. Threes scores the dice that show 3, and so on:

    dice [3, 1, 3, 6, 3]

    Ones    1      one 1
    Threes  9      three 3s
    Fives   0      no 5s
    Sixes   6      one 6

Return the score for `face`, a number from 1 to 6. Right now the six rows
always score 0.

Your `count_faces` from step 2 already knows how many dice show `face`.
"""

from games.fivedice.model import Dice
from learn.fivedice.step02_count_faces import count_faces


def upper_score(dice: Dice, face: int) -> int:
    # TODO: replace this line.
    return 0
