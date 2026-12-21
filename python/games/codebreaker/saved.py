"""Keeps the best score and the chosen option between runs."""

from __future__ import annotations

from typing import Any

from games.codebreaker.model import MAX_GUESSES
from games.shared import storage

BEST_KEY = "codebreaker.best"
SHOW_POSSIBLE_KEY = "codebreaker.show_possible"


def read_best(stored: Any) -> int | None:
    """A best score from whatever was stored: a whole number of guesses, or None."""
    if isinstance(stored, int) and not isinstance(stored, bool) and 1 <= stored <= MAX_GUESSES:
        return stored
    return None


def load_best() -> int | None:
    return read_best(storage.load(BEST_KEY, None))


def save_best(best: int | None) -> None:
    storage.save(BEST_KEY, best)


def load_show_possible() -> bool:
    """Whether to show how many codes are still possible. Off unless chosen."""
    return storage.load(SHOW_POSSIBLE_KEY, False) is True


def save_show_possible(show: bool) -> None:
    storage.save(SHOW_POSSIBLE_KEY, show)
