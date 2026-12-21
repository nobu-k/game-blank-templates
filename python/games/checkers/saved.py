"""Keeps the chosen options between runs."""

from __future__ import annotations

from games.checkers.model import LEVELS, Level, Players
from games.shared import storage

OPTIONS_KEY = "checkers.options"
DEFAULT_OPTIONS: tuple[Players, Level] = (1, "easy")


def load_options() -> tuple[Players, Level]:
    stored = storage.load(OPTIONS_KEY, None)
    if not isinstance(stored, dict):
        return DEFAULT_OPTIONS
    players = 2 if stored.get("players") == 2 else 1
    level = stored.get("level") if stored.get("level") in LEVELS else DEFAULT_OPTIONS[1]
    return players, level


def save_options(players: Players, level: Level) -> None:
    storage.save(OPTIONS_KEY, {"players": players, "level": level})
