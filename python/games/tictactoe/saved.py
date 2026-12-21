"""Keeps the tally and the chosen options between runs."""

from __future__ import annotations

from games.shared import storage
from games.tictactoe.model import LEVELS, OPPONENTS, Level, Players, Score, Tally

TALLY_KEY = "tictactoe.tally"
OPTIONS_KEY = "tictactoe.options"
DEFAULT_OPTIONS: tuple[Players, Level] = (1, "medium")


def _count(value) -> int:
    return value if isinstance(value, int) and not isinstance(value, bool) and value > 0 else 0


def _read_score(value) -> Score:
    if not isinstance(value, dict):
        return Score()
    return Score(_count(value.get("X")), _count(value.get("O")), _count(value.get("draws")))


def load_tally() -> Tally:
    stored = storage.load(TALLY_KEY, None)
    return {opponent: _read_score(stored.get(opponent) if isinstance(stored, dict) else None) for opponent in OPPONENTS}


def save_tally(tally: Tally) -> None:
    storage.save(TALLY_KEY, {opponent: {"X": score.x, "O": score.o, "draws": score.draws} for opponent, score in tally.items()})


def load_options() -> tuple[Players, Level]:
    stored = storage.load(OPTIONS_KEY, None)
    if not isinstance(stored, dict):
        return DEFAULT_OPTIONS
    players = 2 if stored.get("players") == 2 else 1
    level = stored.get("level") if stored.get("level") in LEVELS else DEFAULT_OPTIONS[1]
    return players, level


def save_options(players: Players, level: Level) -> None:
    storage.save(OPTIONS_KEY, {"players": players, "level": level})
