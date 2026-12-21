"""Keeps the win streak between runs."""

from __future__ import annotations

from typing import Any

from games.shared import storage
from games.wordguess.model import Streak

STREAK_KEY = "wordguess.streak"


def is_count(value: Any) -> bool:
    return isinstance(value, int) and not isinstance(value, bool) and value >= 0


def read_streak(stored: Any) -> Streak:
    """A streak from whatever was stored, or a streak of 0 if it makes no sense."""
    if not isinstance(stored, dict):
        return Streak(0, 0)
    current = stored.get("current")
    best = stored.get("best")
    now = current if is_count(current) else 0
    return Streak(now, max(now, best if is_count(best) else 0))


def load_streak() -> Streak:
    return read_streak(storage.load(STREAK_KEY, None))


def save_streak(streak: Streak) -> None:
    storage.save(STREAK_KEY, {"current": streak.current, "best": streak.best})
