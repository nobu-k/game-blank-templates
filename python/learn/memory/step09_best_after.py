"""
Step 9: remember the best game

When you win, the game asks this function for the new best score. best is
the fewest turns a game at this size was won in so far, or None if none was
won yet. turns is how many turns this game took.

Return the new best score: the smaller of the two numbers, or turns if best
is None.

    best_after(None, 20)   --->   20    the first win is the best so far
    best_after(15, 20)     --->   15
    best_after(15, 12)     --->   12    a new best!

Right now it returns best, so the best score never changes.
"""


def best_after(best: int | None, turns: int) -> int | None:
    # TODO: replace this line.
    return best
