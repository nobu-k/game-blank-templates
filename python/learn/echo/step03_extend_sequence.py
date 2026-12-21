"""
Step 3: add a random pad

Each round, the sequence gets one pad longer. Return a new list with all
the pads of `sequence`, and one random pad at the end:

    extend_sequence([2, 0], random)   --->   [2, 0, 1]  or  [2, 0, 3]  or …

`random()` gives a number from 0 up to 1, but never 1 itself. Multiply it
by 4 and drop the part after the decimal point with int(), and you get a
whole number from 0 to 3: a pad.

    random()                 0     0.3     0.5     0.99
    random() * 4             0     1.2     2.0     3.96
    int(random() * 4)        0     1       2       3

Right now the new pad is always pad 0, the red circle. Put your random pad
where the 0 is. [*sequence, 0] makes a new list: it copies the pads of
`sequence` and adds one more, and leaves `sequence` itself as it is.
"""

import random

from games.echo.model import Sequence


def extend_sequence(sequence: Sequence, random=random.random) -> Sequence:
    # TODO: add a random pad instead of pad 0.
    return [*sequence, 0]
