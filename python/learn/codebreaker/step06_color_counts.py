"""
Step 6: count each color

Return how many times each color is in `pegs`, as a list of 6 numbers:
`counts[0]` is the number of reds, `counts[1]` the number of yellows, and
so on.

    color_counts([0, 2, 2, 5])   --->   [1, 0, 2, 0, 0, 1]
                                         one red, two blues, one white

Right now every count stays 0. Go through `pegs` with a loop, and for each
color in it, add 1 to that color's count.

The game uses these counts to find the right colors in the wrong place.
With every count at 0, it never finds any.
"""

from games.codebreaker.model import Code


def color_counts(pegs: Code) -> list[int]:
    # TODO: count the colors in pegs.
    counts = [0, 0, 0, 0, 0, 0]
    return counts
