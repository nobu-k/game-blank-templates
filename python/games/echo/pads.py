"""How each pad looks and sounds, from pad 0 at the top left to pad 3."""

from __future__ import annotations

import math
from dataclasses import dataclass

from games.shared import theme


@dataclass(frozen=True)
class PadLook:
    #: As the game names it, such as "red circle".
    name: str
    #: The pad, and a darker ink for its symbol when lit.
    color: tuple[int, int, int]
    ink: tuple[int, int, int]
    #: The outline of the symbol on the pad, in a 24 by 24 box.
    symbol: tuple[tuple[float, float], ...]
    #: The arrow key that presses the pad, as shown on it.
    arrow: str
    #: The pad's tone, in hertz. Together the four make a major chord.
    frequency: float


def circle(cx: float, cy: float, r: float, points: int = 48) -> tuple[tuple[float, float], ...]:
    return tuple((cx + r * math.cos(2 * math.pi * i / points), cy + r * math.sin(2 * math.pi * i / points)) for i in range(points))


PADS: tuple[PadLook, ...] = (
    PadLook("red circle", theme.RED, theme.RED_INK, circle(12, 12, 6.6), "up", 392.0),  # G4
    PadLook("blue triangle", theme.BLUE, theme.BLUE_INK, ((12, 4.8), (19.6, 18), (4.4, 18)), "right", 523.25),  # C5
    PadLook("yellow diamond", theme.YELLOW, theme.YELLOW_INK, ((12, 4.2), (19.4, 12), (12, 19.8), (4.6, 12)), "left", 659.25),  # E5
    PadLook(
        "purple star",
        theme.PURPLE,
        theme.PURPLE_INK,
        (
            (12, 4.6), (14, 9.85), (19.61, 10.13), (15.23, 13.65), (16.7, 19.07),
            (12, 16), (7.3, 19.07), (8.77, 13.65), (4.39, 10.13), (10, 9.85),
        ),
        "down",
        783.99,  # G5
    ),
)


def look_of(pad) -> PadLook | None:
    """The look of pad, or None for a pad that doesn't exist, such as 7 or 2.5."""
    if isinstance(pad, int) and not isinstance(pad, bool) and 0 <= pad < len(PADS):
        return PADS[pad]
    return None


def pad_name(pad) -> str:
    """The name of a pad, even one that doesn't exist."""
    look = look_of(pad)
    return look.name if look else f"pad {pad}"
