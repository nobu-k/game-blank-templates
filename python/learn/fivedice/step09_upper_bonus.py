"""
Step 9: earn the bonus

`sheet` holds the scores so far, by category, such as
{'ones': 3, 'fours': 16, 'chance': 22}. A row you haven't scored yet isn't
in it, so here sheet['twos'] raises a KeyError. sheet.get('twos') gives None
instead, and sheet.get('twos', 0) gives 0.

When Ones to Sixes add up to 63 or more, you earn a bonus of 35 points.
That's three of each face, or a few more of the high ones. Return 35 when
the sheet earns it, and 0 when it doesn't.

Right now everybody gets the bonus, even with an empty sheet.

`UPPER` holds those six categories: ('ones', 'twos', 'threes', 'fours',
'fives', 'sixes').
"""

from games.fivedice.model import UPPER, Sheet


def upper_bonus(sheet: Sheet) -> int:
    # TODO: replace this line.
    return 35
