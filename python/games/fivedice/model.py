"""The shapes of Five Dice's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass

#: The faces of the five dice from left to right, each a number from 1 to 6.
Dice = list[int]
#: For each die, from left to right, whether you keep it when you roll again.
Kept = list[bool]
#: The scores written on the sheet so far, by category. A category that hasn't
#: been scored yet isn't in it: sheet.get('full_house') is None until then.
Sheet = dict[str, int]

#: The top half of the sheet: one row for each face.
UPPER = ("ones", "twos", "threes", "fours", "fives", "sixes")

#: The bottom half of the sheet: the combinations.
LOWER = ("three_kind", "four_kind", "full_house", "small_straight", "large_straight", "five_kind", "chance")

#: Every row of the score sheet, top to bottom.
CATEGORIES = UPPER + LOWER

#: What the sheet calls each row.
CATEGORY_NAMES = {
    "ones": "Ones",
    "twos": "Twos",
    "threes": "Threes",
    "fours": "Fours",
    "fives": "Fives",
    "sixes": "Sixes",
    "three_kind": "Three of a kind",
    "four_kind": "Four of a kind",
    "full_house": "Full house",
    "small_straight": "Small straight",
    "large_straight": "Large straight",
    "five_kind": "Five of a kind",
    "chance": "Chance",
}

DICE_COUNT = 5
ROLLS_PER_TURN = 3
#: One turn for every row of the sheet.
TURNS = len(CATEGORIES)
#: Ones to Sixes earn a bonus when they add up to this or more.
BONUS_AT = 63

#: How long the dice tumble before they land, in seconds.
TUMBLE_TIME = 0.52


@dataclass(frozen=True)
class GameState:
    dice: Dice
    kept: Kept
    #: How often the dice were rolled this turn: 0 before the first roll.
    rolls: int
    sheet: Sheet
    #: The category scored last, or None before the first one.
    last: str | None
    #: The highest total of any game, which the app saves.
    best: int
    #: best when this game started, to tell whether it set a new one.
    best_before: int
    #: Goes up with every roll, so the app can tell which dice to animate.
    roll_count: int
    #: For each die, the roll_count of the roll that last threw it.
    rolled_at: tuple[int, ...]
