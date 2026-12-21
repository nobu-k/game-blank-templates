"""
Step 11: speed up

Every ten rows you clear, the level goes up by one. Return how many rows a
second pieces fall at `level`: 1 at level 1, and half a row a second more
for every level after that, but never more than 10.

    level    1     2     3     4    ...    19    20    30
    speed    1   1.5     2   2.5    ...    10    10    10

Right now pieces fall 1 row a second at every level.
"""


def speed_for(level: int) -> float:
    # TODO: replace this line.
    return 1
