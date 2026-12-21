"""
Step 8: keep score

`owners` has a row for each row of boxes, with the owner of each box:
'blue', 'red', or None for a box that nobody has yet.

    [['blue', 'red', None],
     ['blue', None, None],        2 blue boxes and 2 red ones:
     [None, None, 'red']]         Scores(blue=2, red=2)

Return a Scores with the number of boxes each player has.

Right now this says 0 for both, so the numbers at the top never change.
"""

from games.dotsandboxes.model import Owners, Scores


def scores(owners: Owners) -> Scores:
    # TODO: replace this line.
    return Scores(blue=0, red=0)
