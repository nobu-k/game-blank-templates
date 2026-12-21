"""The steps of Five Dice, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.fivedice.describe import describe_lower, describe_sheet
from games.fivedice.model import LOWER
from games.shared.checks import Step, check

NONE_KEPT = [False, False, False, False, False]


def sequence(*values):
    """Gives the numbers in values one after the other, for a random() that can be checked."""
    position = [0]

    def next_value():
        value = values[position[0] % len(values)]
        position[0] += 1
        return value

    return next_value


def describe_list(value) -> str:
    """A list as Python writes it, such as [3, 1, 3, 6, 3]. A tuple counts too."""
    return repr(list(value)) if isinstance(value, (list, tuple)) else repr(value)


def counts_of(dice) -> list[int]:
    """The counts that count_faces gives for these dice, worked out here so a check never depends on the learner's."""
    return [list(dice).count(face) for face in range(7)]


def dice_context(dice):
    return [("dice", repr(list(dice)))]


def counts_context(dice):
    return [*dice_context(dice), ("counts", repr(counts_of(dice)))]


def sheet_context(sheet):
    return [("sheet", describe_sheet(sheet))]


THREE_OF_EACH = {"ones": 3, "twos": 6, "threes": 9, "fours": 12, "fives": 15, "sixes": 18}

FULL_SHEET = {
    **THREE_OF_EACH,
    "three_kind": 24,
    "four_kind": 0,
    "full_house": 25,
    "small_straight": 30,
    "large_straight": 0,
    "five_kind": 0,
    "chance": 21,
}

SHORT_SHEET = {
    "ones": 2,
    "twos": 4,
    "threes": 9,
    "fours": 8,
    "fives": 15,
    "sixes": 12,
    "three_kind": 17,
    "four_kind": 22,
    "full_house": 25,
    "small_straight": 30,
    "large_straight": 40,
    "five_kind": 50,
    "chance": 23,
}


def roll_dice_checks(rules):
    def roll(call, dice, kept, random, expected):
        return check(
            call,
            lambda: rules.roll_dice(list(dice), list(kept), random),
            expected,
            describe_list,
            [*dice_context(dice), ("kept", repr(list(kept)))],
        )

    def unchanged():
        dice = [1, 1, 1, 1, 1]
        rules.roll_dice(dice, list(NONE_KEPT), lambda: 0.99)
        return dice

    return [
        roll("roll_dice(dice, kept, lambda: 0.99)", [1, 1, 1, 1, 1], NONE_KEPT, lambda: 0.99, "[6, 6, 6, 6, 6]"),
        roll("roll_dice(dice, kept, lambda: 0)", [6, 6, 6, 6, 6], NONE_KEPT, lambda: 0, "[1, 1, 1, 1, 1]"),
        roll(
            "roll_dice(dice, kept, random), where random() gives 0, then 0.2, 0.4, 0.6 and 0.8",
            [6, 6, 6, 6, 6],
            NONE_KEPT,
            sequence(0, 0.2, 0.4, 0.6, 0.8),
            "[1, 2, 3, 4, 5]",
        ),
        roll("roll_dice(dice, kept, lambda: 0.5)", [2, 3, 4, 5, 6], [True, False, True, False, False], lambda: 0.5, "[2, 4, 4, 4, 4]"),
        check("dice after roll_dice(dice, kept, lambda: 0.99)", unchanged, "[1, 1, 1, 1, 1]", describe_list),
    ]


def count_faces_checks(rules):
    return [
        check(f"count_faces({dice!r})", lambda dice=dice: rules.count_faces(list(dice)), repr(counts_of(dice)), describe_list)
        for dice in ([3, 1, 3, 6, 3], [5, 5, 5, 5, 5], [2, 6, 4, 1, 5], [])
    ]


def sum_of_dice_checks(rules):
    cases = [([1, 2, 3, 4, 5], 15), ([6, 6, 6, 6, 6], 30), ([2, 3, 3, 5, 1], 14), ([], 0)]
    return [check(f"sum_of_dice({dice!r})", lambda dice=dice: rules.sum_of_dice(list(dice)), repr(total)) for dice, total in cases]


def upper_score_checks(rules):
    cases = [([3, 1, 3, 6, 3], 3, 9), ([3, 1, 3, 6, 3], 1, 1), ([3, 1, 3, 6, 3], 5, 0), ([6, 6, 6, 6, 6], 6, 30)]
    return [
        check(f"upper_score({dice!r}, {face})", lambda dice=dice, face=face: rules.upper_score(list(dice), face), repr(score))
        for dice, face, score in cases
    ]


def has_of_a_kind_checks(rules):
    cases = [
        ([4, 4, 2, 4, 6], 3, True),
        ([4, 4, 2, 4, 4], 3, True),
        ([5, 5, 5, 5, 5], 4, True),
        ([4, 4, 2, 4, 4], 5, False),
        ([1, 2, 2, 3, 3], 3, False),
    ]
    return [
        check(f"has_of_a_kind(counts, {n})", lambda dice=dice, n=n: rules.has_of_a_kind(counts_of(dice), n), repr(result), repr, counts_context(dice))
        for dice, n, result in cases
    ]


def is_full_house_checks(rules):
    cases = [([2, 5, 2, 5, 5], True), ([6, 1, 1, 6, 6], True), ([2, 2, 2, 2, 5], False), ([3, 3, 3, 3, 3], False), ([1, 1, 2, 2, 3], False)]
    return [
        check("is_full_house(counts)", lambda dice=dice: rules.is_full_house(counts_of(dice)), repr(result), repr, counts_context(dice))
        for dice, result in cases
    ]


def longest_run_checks(rules):
    cases = [([3, 1, 4, 2, 6], 4), ([6, 2, 5, 3, 4], 5), ([1, 2, 4, 5, 6], 3), ([2, 3, 2, 3, 6], 2), ([5, 5, 5, 5, 5], 1)]
    return [check(f"longest_run({dice!r})", lambda dice=dice: rules.longest_run(list(dice)), repr(run)) for dice, run in cases]


def score_for_checks(rules):
    cases = [
        ([3, 3, 3, 3, 3], [15, 15, 0, 0, 0, 50, 15]),
        ([2, 5, 2, 5, 5], [19, 0, 25, 0, 0, 0, 19]),
        ([6, 6, 1, 6, 6], [25, 25, 0, 0, 0, 0, 25]),
        ([4, 3, 1, 2, 4], [0, 0, 0, 30, 0, 0, 14]),
        ([6, 2, 5, 3, 4], [0, 0, 0, 30, 40, 0, 20]),
    ]
    return [
        check(
            f"score_for(category, {dice!r}) for each row of the lower half",
            lambda dice=dice: [rules.score_for(category, list(dice)) for category in LOWER],
            describe_lower(scores),
            describe_lower,
        )
        for dice, scores in cases
    ]


def upper_bonus_checks(rules):
    cases = [
        ({}, 0),
        (THREE_OF_EACH, 35),
        ({**THREE_OF_EACH, "ones": 2}, 0),
        ({"fours": 16, "fives": 25, "sixes": 30, "chance": 30}, 35),
        ({"ones": 4, "twos": 8, "threes": 9, "five_kind": 50, "chance": 25}, 0),
    ]
    return [
        check("upper_bonus(sheet)", lambda sheet=sheet: rules.upper_bonus(dict(sheet)), repr(bonus), repr, sheet_context(sheet))
        for sheet, bonus in cases
    ]


def total_score_checks(rules):
    cases = [({}, 0), ({"ones": 3, "full_house": 25, "chance": 22}, 50), (FULL_SHEET, 198), (SHORT_SHEET, 257)]
    return [
        check("total_score(sheet)", lambda sheet=sheet: rules.total_score(dict(sheet)), repr(total), repr, sheet_context(sheet))
        for sheet, total in cases
    ]


STEPS = [
    Step("roll_dice", "step01_roll_dice.py", "Roll the dice you don't keep.",
         "enumerate(dice) gives each die with its index, and kept[index] says whether to keep it. int(random() * 6) is a whole number from 0 to 5: add 1. "
         "A list comprehension makes the new list: [... for index, die in enumerate(dice)], and 'a if condition else b' picks one of two values.",
         "Press Roll: the dice land on random faces. Click a die to keep it, then roll again: only the others change. When you're done, pick any row on the sheet to end the turn.",
         roll_dice_checks),
    Step("count_faces", "step02_count_faces.py", "Count how many dice show each face.",
         "Go through the dice with for die in dice:, and add 1 to the count for that face: counts[die] += 1.",
         "Keep matching dice and roll again until three of them match: the tray under the dice says Three of a kind. Four and five of a kind show up too.",
         count_faces_checks),
    Step("sum_of_dice", "step03_sum_of_dice.py", "Add up the dice.",
         "Start with total = 0, add each die to it in a for loop, and return total after the loop.",
         "Roll, then look at Chance on the sheet: it shows what your dice add up to. Click it to score that.",
         sum_of_dice_checks),
    Step("upper_score", "step04_upper_score.py", "Score the dice that show one face.",
         "count_faces(dice)[face] is how many dice show face, and each of them is worth face points. Or add up the dice that equal face in a loop.",
         "Roll: the rows from Ones to Sixes show what they would score. Keep the dice of one face, roll for more of them, then click its row.",
         upper_score_checks),
    Step("has_of_a_kind", "step05_has_of_a_kind.py", "Find out whether at least n dice show the same face.",
         "Loop over the counts and return True as soon as one of them is n or more. After the loop, return False. any(count >= n for count in counts) does the same in one line.",
         "Keep matching dice until four of them match: the tray now says Three of a kind as well as Four of a kind, because four 4s are three 4s too.",
         has_of_a_kind_checks),
    Step("is_full_house", "step06_is_full_house.py", "Spot three of one face and two of another.",
         "3 in counts is True when some face shows on exactly three dice. You need that and the same for two: put them together with and.",
         "Keep three of one face and two of another, or roll until you get them: the tray says Full house.",
         is_full_house_checks),
    Step("longest_run", "step07_longest_run.py", "Find the most faces in a row.",
         "for face in range(1, 7): goes through the faces, and face in dice tells you whether a die shows one. max(longest, run) is the bigger of the two.",
         "Roll four faces in a row, such as 2 3 4 5: the tray says Small straight. With five in a row it says Large straight as well.",
         longest_run_checks),
    Step("score_for", "step08_score_for.py", "Score the six rows that need a combination.",
         "Put both tests in one if with and, such as if category == 'full_house' and is_full_house(counts): return 25. A row the dice don't make goes on to the return 0 at the end.",
         "The whole sheet scores now: Three of a kind, Full house, the straights and Five of a kind show their points when your dice make them, and 0 when they don't.",
         score_for_checks),
    Step("upper_bonus", "step09_upper_bonus.py", "Give 35 points when Ones to Sixes add up to 63 or more.",
         "Loop with for category in UPPER: and add sheet.get(category, 0) to a total: a row that isn't on the sheet yet counts 0 that way.",
         "The Bonus row no longer gives away 35 points: you earn them when Ones to Sixes add up to 63 or more. The number beside Bonus shows how far you are.",
         upper_bonus_checks),
    Step("total_score", "step10_total_score.py", "Add up every score on the sheet, with the bonus.",
         "Start with total = upper_bonus(sheet), then add sheet.get(category, 0) for each category in CATEGORIES.",
         "Your score adds up as you play. Fill all 13 rows to finish the game: Best keeps your highest total.",
         total_score_checks),
]
