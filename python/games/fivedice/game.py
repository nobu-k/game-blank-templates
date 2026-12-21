"""The logic of Five Dice as small functions, in the order in which the
exercises in learn/fivedice/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from typing import Callable

from games.fivedice.model import CATEGORIES, UPPER, Dice, Kept, Sheet


def roll_dice(dice: Dice, kept: Kept, random: Callable[[], float] = random.random) -> Dice:
    """New dice: a kept die shows the same face, every other one a random face from 1 to 6."""
    return [die if kept[index] else int(random() * 6) + 1 for index, die in enumerate(dice)]


def count_faces(dice: Dice) -> list[int]:
    """How many dice show each face: counts[face] for faces 1 to 6, and counts[0] is 0."""
    counts = [0, 0, 0, 0, 0, 0, 0]
    for die in dice:
        counts[die] += 1
    return counts


def sum_of_dice(dice: Dice) -> int:
    """The faces of all the dice added up."""
    total = 0
    for die in dice:
        total += die
    return total


def upper_score(dice: Dice, face: int) -> int:
    """What Ones to Sixes score: the dice that show face, added up."""
    return count_faces(dice)[face] * face


def has_of_a_kind(counts: list[int], n: int) -> bool:
    """Whether at least n dice show the same face."""
    return any(count >= n for count in counts)


def is_full_house(counts: list[int]) -> bool:
    """Whether the dice are three of one face and two of another."""
    return 3 in counts and 2 in counts


def longest_run(dice: Dice) -> int:
    """The most faces in a row that the dice show, such as 4 for 3 1 4 2 6."""
    run = 0
    longest = 0
    for face in range(1, 7):
        run = run + 1 if face in dice else 0
        longest = max(longest, run)
    return longest


def score_for(category: str, dice: Dice) -> int:
    """What the dice would score in a category."""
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

    counts = count_faces(dice)
    run = longest_run(dice)
    if category == "three_kind" and has_of_a_kind(counts, 3):
        return sum_of_dice(dice)
    if category == "four_kind" and has_of_a_kind(counts, 4):
        return sum_of_dice(dice)
    if category == "full_house" and is_full_house(counts):
        return 25
    if category == "small_straight" and run >= 4:
        return 30
    if category == "large_straight" and run == 5:
        return 40
    if category == "five_kind" and has_of_a_kind(counts, 5):
        return 50
    return 0


def upper_bonus(sheet: Sheet) -> int:
    """35 points when Ones to Sixes add up to 63 or more, otherwise 0."""
    total = 0
    for category in UPPER:
        total += sheet.get(category, 0)
    return 35 if total >= 63 else 0


def total_score(sheet: Sheet) -> int:
    """Every score on the sheet added up, with the bonus."""
    total = upper_bonus(sheet)
    for category in CATEGORIES:
        total += sheet.get(category, 0)
    return total
