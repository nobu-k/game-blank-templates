"""
Step 8: score every row

The sheet asks this function what the dice would score in each empty row,
and writes it down when you pick one. Ones to Sixes and Chance work
already. The six rows in between score 0 for now.

Each of them scores only when the dice make it, and 0 otherwise:

    category          the dice make it when          points
    'three_kind'      has_of_a_kind(counts, 3)       all the dice added up
    'four_kind'       has_of_a_kind(counts, 4)       all the dice added up
    'full_house'      is_full_house(counts)          25
    'small_straight'  longest_run(dice) is 4 or 5    30
    'large_straight'  longest_run(dice) is 5         40
    'five_kind'       has_of_a_kind(counts, 5)       50

One way to do it:

  1. Count the faces once: counts = count_faces(dice)
  2. For each of the six rows, write an if that checks the category and
     whether the dice make it, and returns the points.
  3. Keep the return 0 at the end: it's what a row scores when the dice
     don't make it.

So [2, 5, 2, 5, 5] scores 25 as a full house and 19 as three of a kind,
but 0 as four of a kind.
"""

from games.fivedice.model import Dice
from learn.fivedice.step02_count_faces import count_faces
from learn.fivedice.step03_sum_of_dice import sum_of_dice
from learn.fivedice.step04_upper_score import upper_score
from learn.fivedice.step05_has_of_a_kind import has_of_a_kind
from learn.fivedice.step06_is_full_house import is_full_house
from learn.fivedice.step07_longest_run import longest_run


def score_for(category: str, dice: Dice) -> int:
    if category == "ones":
        return upper_score(dice, 1)
    if category == "twos":
        return upper_score(dice, 2)
    if category == "threes":
        return upper_score(dice, 3)
    if category == "fours":
        return upper_score(dice, 4)
    if category == "fives":
        return upper_score(dice, 5)
    if category == "sixes":
        return upper_score(dice, 6)
    if category == "chance":
        return sum_of_dice(dice)

    # TODO: score the other six rows here.
    return 0
