"""
Step 1: roll the dice

Each turn you roll five dice up to three times. This function gets the
dice as they are, such as [2, 3, 4, 5, 6], and for each die whether you
keep it, such as [True, False, True, False, False].

Return new dice in the same order. A die you keep shows the same face.
Every other die gets a random face from 1 to 6:

    dice      [2,    3,     4,    5,     6    ]
    kept      [True, False, True, False, False]
    result    [2,    ?,     4,    ?,     ?    ]

Make a new list for them, and leave the list you're given as it is.

Right now the dice come back as they were: they tumble, then land on five
1s every time.

Call `random()` to get a random number. It works just like
`random.random()` from Python's random module: the number is at least 0
and always less than 1, such as 0.7316. Call it once for each die you roll.
"""

import random

from games.fivedice.model import Dice, Kept


def roll_dice(dice: Dice, kept: Kept, random=random.random) -> Dice:
    # TODO: replace this line.
    return dice
