"""Keeps the fewest moves and the number of discs between runs."""

from __future__ import annotations

from typing import Any

from games.shared import storage
from games.towers.model import DEFAULT_SIZE, SIZES

BEST_KEY = "towers.best"
SIZE_KEY = "towers.size"


def is_count(value: Any) -> bool:
    return isinstance(value, int) and not isinstance(value, bool) and value > 0


def load_best() -> dict[int, int]:
    """The fewest moves saved earlier for each number of discs, if any."""
    stored = storage.load(BEST_KEY, {})
    if not isinstance(stored, dict):
        return {}
    return {size: stored[str(size)] for size in SIZES if is_count(stored.get(str(size)))}


def save_best(best: dict[int, int]) -> None:
    storage.save(BEST_KEY, {str(size): moves for size, moves in best.items()})


def load_size() -> int:
    """The number of discs picked last time."""
    stored = storage.load(SIZE_KEY, DEFAULT_SIZE)
    return stored if stored in SIZES and not isinstance(stored, bool) else DEFAULT_SIZE


def save_size(size: int) -> None:
    storage.save(SIZE_KEY, size)
