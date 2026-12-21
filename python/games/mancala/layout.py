"""Where the pits, stores and stones are drawn, in board units: the board is
WIDTH by HEIGHT, and the window scales it to fit."""

from __future__ import annotations

import math
from typing import NamedTuple

WIDTH = 800
HEIGHT = 284

#: Each pit and store has a column 100 wide: purple's store, six pits, green's store.
COLUMN = 100
PIT_RADIUS = 40
TOP_ROW = 82
BOTTOM_ROW = 202

#: The two rows of pits each lie in a tray, and the stores are as tall as both.
TRAY_TOP = 34
TRAY_BOTTOM = 250
MIDDLE = (TRAY_TOP + TRAY_BOTTOM) / 2
TRAY_HEIGHT = 96
TRAY_LEFT = 104
TRAY_WIDTH = 592
STORE_WIDTH = 84

#: Where the numbers go: above the top row and below the bottom one.
TOP_LABELS = 17
BOTTOM_LABELS = 268


def is_store(index: int) -> bool:
    return index in (6, 13)


def is_top(index: int) -> bool:
    """Whether index is on the top row, or is purple's store on the left."""
    return index > 6


def column_of(index: int) -> int:
    """The column of a pit or store from the left: 0 is purple's store, 7 green's."""
    if index == 13:
        return 0
    if index == 6:
        return 7
    return index + 1 if index < 6 else 13 - index


def center_of(index: int) -> tuple[float, float]:
    """The middle of a pit or store."""
    x = column_of(index) * COLUMN + COLUMN / 2
    if is_store(index):
        return x, MIDDLE
    return x, TOP_ROW if is_top(index) else BOTTOM_ROW


def pit_at(x: float, y: float) -> int | None:
    """The pit under a point, or None if there is none."""
    column = math.floor(x / COLUMN)
    if column < 1 or column > 6 or y < TRAY_TOP - 20 or y > TRAY_BOTTOM + 20:
        return None
    return 13 - column if y < MIDDLE else column - 1


def label_of(index: int) -> tuple[float, float]:
    """Where the number of stones in a pit or store is written."""
    return center_of(index)[0], TOP_LABELS if is_top(index) else BOTTOM_LABELS


def hand_of(index: int) -> tuple[float, float]:
    """Where the hand hovers over a pit or store: at its edge, toward the middle."""
    x, y = center_of(index)
    if is_store(index):
        return x, y
    return x, y + PIT_RADIUS if is_top(index) else y - PIT_RADIUS


class Stone(NamedTuple):
    """Where a stone lies, from the middle of its pit or store, and how big it is."""

    x: float
    y: float
    r: float
    #: Which of the four shades it has.
    shade: int


GOLDEN_ANGLE = math.pi * (3 - math.sqrt(5))


def _pit_stones(count: int, index: int) -> list[Stone]:
    """Stones in a pit, spiraling out from the middle. Up to 10 have their
    full size, and more get smaller so that they still fit."""
    scale = math.sqrt(10 / max(count, 10))
    spread = 9.6 * scale
    turn = index * 1.7
    stones = []
    for stone in range(count):
        angle = stone * GOLDEN_ANGLE + turn
        distance = spread * math.sqrt(stone + 0.5)
        stones.append(Stone(math.cos(angle) * distance, math.sin(angle) * distance, max(9 * scale, 3.5), (index * 5 + stone * 3) % 4))
    return stones


def _store_places() -> list[tuple[float, float]]:
    """Places in a store, closest to its middle first, in rows that interlock."""
    places = []
    for row in range(-6, 7):
        xs = [-25.5, -8.5, 8.5, 25.5] if row % 2 == 0 else [-17, 0, 17]
        places += [(x, row * 15) for x in xs]
    return sorted(places, key=lambda place: (place[0] / 0.8) ** 2 + (place[1] / 2.4) ** 2)


STORE_PLACES = _store_places()


def _store_stones(count: int, index: int) -> list[Stone]:
    """Stones in a store, heaped from the middle out."""
    scale = math.sqrt(len(STORE_PLACES) / max(count, len(STORE_PLACES)))
    stones = []
    for stone in range(count):
        x, y = STORE_PLACES[stone % len(STORE_PLACES)]
        wobble = (stone * 7 + index) % 5 - 2
        stones.append(Stone(x * scale + wobble * 0.6, y * scale - wobble * 0.5, 8.2 * scale, (index + stone * 3) % 4))
    return stones


def stones_of(count: int, index: int) -> list[Stone]:
    """Where to draw the stones of a pit or store, around its middle."""
    return _store_stones(count, index) if is_store(index) else _pit_stones(count, index)
