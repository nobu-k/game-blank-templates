"""
Step 4: hide a random code

Every new game gets its hidden code from this function. Right now that's
always [0, 0, 0, 0]: four reds. Press Give up to see it.

Return a list of `length` random colors. Each one is a whole number from 0
up to, but not including, `colors`. The same color may come up more than
once.

Call `random()` once for each peg. It works just like `random.random()`
from Python's random module: it gives a number that is at least 0 and
always less than 1, such as 0.7316.
"""

import random

from games.codebreaker.model import Code


def random_code(length: int, colors: int, random=random.random) -> Code:
    # TODO: replace this line.
    return [0, 0, 0, 0]
