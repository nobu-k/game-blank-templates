"""Dice and sheets as text, for the checks in learn/ and the tests. This file
must not import game.py: in learning mode that is the learner's code."""

from __future__ import annotations

from games.fivedice.model import CATEGORIES, LOWER, Sheet


def describe_sheet(sheet: Sheet) -> str:
    """The scores on a sheet, one per line in sheet order, such as 'fours': 16."""
    lines = [f"{category!r}: {sheet[category]!r}" for category in CATEGORIES if category in sheet]
    return "\n".join(lines) or "nothing scored yet: {}"


def describe_lower(scores) -> str:
    """What the rows of the lower half score with some dice, one per line, as the sheet shows them."""
    scores = list(scores)
    return "\n".join(f"{category!r}: {scores[index]!r}" if index < len(scores) else f"{category!r}: missing" for index, category in enumerate(LOWER))
