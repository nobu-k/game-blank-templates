"""Keeps the tally and the chosen level between runs."""

from __future__ import annotations

from games.seabattle.model import LEVELS, Level, Score, Tally
from games.shared import storage

TALLY_KEY = "seabattle.tally"
LEVEL_KEY = "seabattle.level"
DEFAULT_LEVEL: Level = "hard"


def _count(value) -> int:
    return value if isinstance(value, int) and not isinstance(value, bool) and value > 0 else 0


def _read_score(value) -> Score:
    if not isinstance(value, dict):
        return Score()
    return Score(_count(value.get("wins")), _count(value.get("losses")))


def load_tally() -> Tally:
    stored = storage.load(TALLY_KEY, None)
    return {level: _read_score(stored.get(level) if isinstance(stored, dict) else None) for level in LEVELS}


def save_tally(tally: Tally) -> None:
    storage.save(TALLY_KEY, {level: {"wins": score.wins, "losses": score.losses} for level, score in tally.items()})


def load_level() -> Level:
    stored = storage.load(LEVEL_KEY, None)
    return stored if stored in LEVELS else DEFAULT_LEVEL


def save_level(level: Level) -> None:
    storage.save(LEVEL_KEY, level)
