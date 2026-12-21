"""
Step 10: add up the score

Return every score on the sheet added up, with the bonus from your
`upper_bonus`. Rows that aren't scored yet aren't in `sheet`: leave
them out.

    sheet    {'ones': 3, 'full_house': 25, 'chance': 22}    total 50

Right now the score is always 0: at the top, at the bottom of the sheet
and at the end of the game, so you can never set a best score.

`CATEGORIES` holds all 13 categories, from 'ones' to 'chance'.
"""

from games.fivedice.model import CATEGORIES, Sheet
from learn.fivedice.step09_upper_bonus import upper_bonus


def total_score(sheet: Sheet) -> int:
    # TODO: replace this line.
    return 0
