"""Keeps the chosen options between runs."""

from __future__ import annotations

from games.dotsandboxes.model import LEVELS, SIZES, Level, Players
from games.shared import storage

OPTIONS_KEY = "dotsandboxes.options"
DEFAULT_OPTIONS: tuple[Players, Level, int] = (1, "medium", 4)


def load_options() -> tuple[Players, Level, int]:
    """The number of players, the computer's level and the board size: at
    first 1 player on Medium, 4 x 4."""
    stored = storage.load(OPTIONS_KEY, None)
    if not isinstance(stored, dict):
        return DEFAULT_OPTIONS
    players = 2 if stored.get("players") == 2 else 1
    level = stored.get("level") if stored.get("level") in LEVELS else DEFAULT_OPTIONS[1]
    size = stored.get("size")
    if size not in SIZES or isinstance(size, bool):
        size = DEFAULT_OPTIONS[2]
    return players, level, size


def save_options(players: Players, level: Level, size: int) -> None:
    storage.save(OPTIONS_KEY, {"players": players, "level": level, "size": size})
