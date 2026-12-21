"""
Step 4: catch a wrong pad

After each press, the game asks this function whether every pad you
pressed so far is right: your first press the same as the first pad of the
sequence, your second press the same as the second pad, and so on.

    sequence   [2, 0, 3]

    presses    [2, 0]    --->   True    both right so far
    presses    [2, 1]    --->   False   the second press is wrong
    presses    []        --->   True    nothing pressed yet

Go through `presses` with a for loop. As soon as a press is not the same
as the pad at the same place in `sequence`, return False. If the loop gets
to the end, every press was right: return True.

Right now every press counts as right, so you can't lose.
"""

from games.echo.model import Sequence


def is_correct_so_far(sequence: Sequence, presses: Sequence) -> bool:
    # TODO: replace this line.
    return True
