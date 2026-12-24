"""The colors every game uses, the same as in the web version, and helpers
to mix colors and ease animations."""

import math

PAGE = (230, 237, 241)
TEXT = (22, 36, 47)
MUTED = (82, 101, 116)
CONTROL = (255, 255, 255)
CONTROL_EDGE = (188, 202, 212)
BOARD = (22, 36, 47)
BOARD_LINE = (36, 56, 74)
ACCENT = (29, 98, 201)
ON_ACCENT = (255, 255, 255)
NOTE = (251, 227, 162)
NOTE_TEXT = (61, 42, 0)
PASS = (26, 122, 72)
FAIL = (179, 38, 30)
WHITE = (255, 255, 255)

# What learning mode says about your code: good news, a warning and bad news,
# each with a strong color, a text color and a pale background.
GOOD, GOOD_TEXT, GOOD_BACK = (26, 122, 72), (15, 90, 54), (220, 245, 230)
WARN_TEXT, WARN_BACK = (122, 67, 0), (255, 240, 217)
BAD, BAD_TEXT, BAD_BACK = (196, 51, 42), (156, 34, 27), (253, 227, 225)
#: A check that fails, in the bar that shows how many pass.
BAD_BAR = (240, 198, 194)
#: Over everything behind a window, at BACKDROP_ALPHA of 255.
BACKDROP, BACKDROP_ALPHA = (5, 12, 18), 140

# Piece colors, each with a darker ink for symbols drawn on it.
RED, RED_INK = (238, 90, 82), (163, 35, 31)
YELLOW, YELLOW_INK = (244, 193, 61), (168, 116, 0)
BLUE, BLUE_INK = (63, 142, 240), (17, 74, 150)
GREEN, GREEN_INK = (61, 174, 116), (15, 90, 54)
PURPLE, PURPLE_INK = (177, 132, 238), (95, 47, 166)

PIECES = [(RED, RED_INK), (YELLOW, YELLOW_INK), (BLUE, BLUE_INK), (GREEN, GREEN_INK), (PURPLE, PURPLE_INK)]

# A sixth piece color, the web version's white, with a gray ink: its symbol
# is the star (ui.SHAPES_SIX).
WHITE_PIECE, WHITE_PIECE_INK = (242, 245, 247), (101, 112, 121)

PIECES_SIX = [*PIECES, (WHITE_PIECE, WHITE_PIECE_INK)]


def mix(a, b, t: float):
    """The color t of the way from a to b, t from 0 to 1: mix(a, b, 0.3) looks
    like b at 30% opacity over a."""
    t = max(0.0, min(t, 1.0))
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


# Easing, for animations: each takes how far along it is, from 0 to 1 (values
# outside count as 0 or 1), and gives how far along it looks.


def ease_out(t: float) -> float:
    """Fast at first, then slowing down (quadratic)."""
    t = max(0.0, min(t, 1.0))
    return 1 - (1 - t) ** 2


def ease_out_cubic(t: float) -> float:
    """Like ease_out, slowing down more towards the end (cubic)."""
    t = max(0.0, min(t, 1.0))
    return 1 - (1 - t) ** 3


def ease_out_back(t: float) -> float:
    """Fast at first, going a little past the end before it settles there."""
    t = max(0.0, min(t, 1.0))
    return 1 + 2.7 * (t - 1) ** 3 + 1.7 * (t - 1) ** 2


def ease_in(t: float) -> float:
    """Slow at first, then speeding up (quadratic)."""
    t = max(0.0, min(t, 1.0))
    return t * t


def ease_in_out(t: float) -> float:
    """Slow at both ends, fastest in the middle (half a cosine)."""
    t = max(0.0, min(t, 1.0))
    return (1 - math.cos(math.pi * t)) / 2


def approach(value: float, target: float, step: float) -> float:
    """value moved toward target by at most step, for fading something in or out."""
    return min(target, value + step) if value < target else max(target, value - step)
