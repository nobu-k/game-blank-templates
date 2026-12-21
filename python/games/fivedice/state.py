"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step takes `rules`: the module with the step
functions.
"""

from __future__ import annotations

import math
from dataclasses import replace
from types import ModuleType
from typing import Any, Callable

from games.fivedice.model import CATEGORIES, DICE_COUNT, ROLLS_PER_TURN, TURNS, UPPER, GameState, Sheet


def is_number(value: Any) -> bool:
    """Whether value is a real number: a step that isn't finished yet can give None or worse."""
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)


def start_game(best: int, roll_count: int = 0) -> GameState:
    return GameState(
        dice=[1] * DICE_COUNT,
        kept=[False] * DICE_COUNT,
        rolls=0,
        sheet={},
        last=None,
        best=best,
        best_before=best,
        roll_count=roll_count,
        rolled_at=(roll_count,) * DICE_COUNT,
    )


def is_scored(sheet: Sheet, category: str) -> bool:
    return category in sheet


def is_over(state: GameState) -> bool:
    """Whether every row of the sheet has a score, which ends the game."""
    return all(is_scored(state.sheet, category) for category in CATEGORIES)


def can_roll(state: GameState) -> bool:
    return not is_over(state) and state.rolls < ROLLS_PER_TURN


def can_keep(state: GameState) -> bool:
    """Dice can be kept between the first roll and the last."""
    return 0 < state.rolls < ROLLS_PER_TURN


def can_score(state: GameState, category: str) -> bool:
    return state.rolls > 0 and not is_scored(state.sheet, category)


def turn_number(sheet: Sheet) -> int:
    """The turn being played, from 1 to 13."""
    scored = [category for category in CATEGORIES if is_scored(sheet, category)]
    return min(len(scored) + 1, TURNS)


def upper_sum(sheet: Sheet) -> int:
    """Ones to Sixes added up, to show how close the bonus is."""
    return sum(sheet[category] for category in UPPER if is_number(sheet.get(category)))


def is_upper_done(sheet: Sheet) -> bool:
    """Whether all of Ones to Sixes have a score."""
    return all(is_scored(sheet, category) for category in UPPER)


def roll(rules: ModuleType, state: GameState, random: Callable[[], float]) -> GameState:
    if not can_roll(state):
        return state
    roll_count = state.roll_count + 1
    # One kept flag for every die, however many dice an unfinished step gave.
    kept = [index < len(state.kept) and bool(state.kept[index]) for index in range(len(state.dice))]
    rolled_at = tuple(at if index < len(kept) and kept[index] else roll_count for index, at in enumerate(state.rolled_at))
    return replace(
        state,
        dice=rules.roll_dice(list(state.dice), kept, random),
        rolls=state.rolls + 1,
        roll_count=roll_count,
        rolled_at=rolled_at,
    )


def keep(state: GameState, index: int) -> GameState:
    """Keeps a die for the next roll, or lets it roll again."""
    if not can_keep(state) or not 0 <= index < len(state.dice):
        return state
    kept = [i < len(state.kept) and bool(state.kept[i]) for i in range(max(len(state.kept), len(state.dice)))]
    kept[index] = not kept[index]
    return replace(state, kept=kept)


def score(rules: ModuleType, state: GameState, category: str) -> GameState:
    if not can_score(state, category):
        return state
    sheet = {**state.sheet, category: rules.score_for(category, list(state.dice))}
    after = replace(state, sheet=sheet, rolls=0, kept=[False] * DICE_COUNT, last=category)
    if not is_over(after):
        return after
    # A step that isn't finished yet can give odd totals: those are never a best.
    total = rules.total_score(dict(sheet))
    return replace(after, best=int(total)) if is_number(total) and total > state.best else after


def new_game(state: GameState) -> GameState:
    return start_game(state.best, state.roll_count)


def made_of(rules: ModuleType, dice: list[int]) -> list[str]:
    """The combinations the dice make, by the names on the sheet, for the tray under the dice."""
    counts = rules.count_faces(list(dice))
    if not isinstance(counts, (list, tuple)):
        # An unfinished count_faces that returns nothing: its checks say so.
        counts = []
    run = rules.longest_run(list(dice))
    long = is_number(run)
    made = [
        (rules.has_of_a_kind(counts, 3), "Three of a kind"),
        (rules.has_of_a_kind(counts, 4), "Four of a kind"),
        (rules.is_full_house(counts), "Full house"),
        (long and run >= 4, "Small straight"),
        (long and run >= 5, "Large straight"),
        (rules.has_of_a_kind(counts, 5), "Five of a kind"),
    ]
    return [name for is_made, name in made if is_made]


def read_best(stored: Any) -> int:
    """The best total from whatever was stored, or 0."""
    return int(stored) if is_number(stored) and stored > 0 else 0
