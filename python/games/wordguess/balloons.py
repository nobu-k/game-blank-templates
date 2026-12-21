"""The bunch of balloons beside the word, drawn the way the web version's
picture is: in its units, 168 wide and 216 tall, scaled to fit."""

from __future__ import annotations

import math
from typing import NamedTuple

import pygame

from games.shared import theme, ui
from games.shared.theme import ease_in, ease_in_out, mix

#: The part of the picture's units that is drawn: left, top, width, height.
VIEW = (16, 4, 168, 216)
#: Where the strings meet.
KNOT = (100, 176)
#: Half the width and half the height of a balloon.
RX, RY = 20, 24
#: Shapes are drawn this many times bigger, then scaled down, for smooth edges.
SMOOTH = 3

BLACK = (0, 0, 0)
STRING = mix(theme.BOARD, theme.WHITE, 0.55)


class Balloon(NamedTuple):
    x: float
    y: float
    color: tuple[int, int, int]
    #: After how many wrong letters it pops.
    pops_at: int


#: Where each balloon floats, its color, and after how many wrong letters it
#: pops. The back row comes first, so the front row is drawn over it.
BALLOONS = [
    Balloon(64, 52, theme.RED, 5),
    Balloon(100, 40, theme.YELLOW, 7),
    Balloon(136, 52, theme.BLUE, 3),
    Balloon(44, 94, theme.PURPLE, 1),
    Balloon(82, 90, theme.GREEN, 6),
    Balloon(118, 90, theme.RED, 4),
    Balloon(156, 94, theme.YELLOW, 2),
]

# How long things take, in seconds.
POP_SECONDS = 0.22
SPARK_SECONDS = 0.45
STRING_FADE_SECONDS = 0.3
SWAY_SECONDS = 3.5
RISE_SECONDS = 0.7

Point = tuple[float, float]


def cubic(p0: Point, p1: Point, p2: Point, p3: Point, steps: int = 16) -> list[Point]:
    """Points along a cubic Bézier curve, without the first one."""
    points = []
    for index in range(1, steps + 1):
        t = index / steps
        u = 1 - t
        points.append((
            u**3 * p0[0] + 3 * u * u * t * p1[0] + 3 * u * t * t * p2[0] + t**3 * p3[0],
            u**3 * p0[1] + 3 * u * u * t * p1[1] + 3 * u * t * t * p2[1] + t**3 * p3[1],
        ))
    return points


def quadratic(p0: Point, p1: Point, p2: Point, steps: int = 16) -> list[Point]:
    """Points along a quadratic Bézier curve, the first one included."""
    points = []
    for index in range(steps + 1):
        t = index / steps
        u = 1 - t
        points.append((u * u * p0[0] + 2 * u * t * p1[0] + t * t * p2[0], u * u * p0[1] + 2 * u * t * p1[1] + t * t * p2[1]))
    return points


def body(x: float, y: float) -> list[Point]:
    """A balloon around (x, y): round on top, a little narrower at the bottom."""
    top = (x, y - RY)
    bottom = (x, y + RY)
    return [top, *cubic(top, (x + RX * 1.6, y - RY), (x + RX * 1.05, y + RY * 0.75), bottom),
            *cubic(bottom, (x - RX * 1.05, y + RY * 0.75), (x - RX * 1.6, y - RY), top)[:-1]]


def knot(x: float, y: float) -> list[Point]:
    """The little triangle under a balloon."""
    return [(x - 4, y + RY + 5), (x, y + RY - 1), (x + 4, y + RY + 5)]


def shine(x: float, y: float) -> list[Point]:
    """The light on a balloon: an ellipse, turned by 25 degrees."""
    cx, cy = x - 8, y - 9
    turn = math.radians(25)
    points = []
    for index in range(24):
        angle = index / 24 * 2 * math.pi
        px, py = 4 * math.cos(angle), 7.5 * math.sin(angle)
        points.append((cx + px * math.cos(turn) - py * math.sin(turn), cy + px * math.sin(turn) + py * math.cos(turn)))
    return points


def string(x: float, y: float) -> list[Point]:
    top = y + RY + 4
    return quadratic((x, top), (x + (KNOT[0] - x) * 0.15, (top + KNOT[1]) / 2 + 8), KNOT)


RIBBON = [quadratic((100, 176), (91, 192), (96, 214)), quadratic((100, 176), (108, 190), (107, 210))]
#: The bow where the strings meet: two loops.
BOW = [
    [(100, 176), *cubic((100, 176), (94, 167), (83, 168), (85, 176)), *cubic((85, 176), (87, 184), (94, 180), (100, 176))],
    [(100, 176), *cubic((100, 176), (106, 167), (117, 168), (115, 176)), *cubic((115, 176), (113, 184), (106, 180), (100, 176))],
]
#: Short lines that fly out when a balloon pops: their directions.
SPARKS = [(math.cos(index * math.pi / 4 + math.pi / 8), math.sin(index * math.pi / 4 + math.pi / 8)) for index in range(8)]


def swing(clock: float, seconds: float) -> float:
    """From 0 to 1 and back, every 2 * seconds, easing in and out at both ends."""
    phase = clock / seconds % 2
    return ease_in_out(phase if phase <= 1 else 2 - phase)


def pop(age: float) -> tuple[float, float]:
    """How big a popping balloon is, and how much of it shows."""
    t = age / POP_SECONDS
    if t < 0.6:
        return 1 + 0.25 * ease_in(t / 0.6), 1.0
    done = ease_in((t - 0.6) / 0.4)
    return 1.25 + 0.15 * done, 1 - done


def thick_line(surface: pygame.Surface, color, points: list[Point], width: float) -> None:
    """A line through points with round ends."""
    pygame.draw.lines(surface, color, False, points, max(1, round(width)))
    for point in (points[0], points[-1]):
        pygame.draw.circle(surface, color, point, width / 2)


class Pen:
    """Turns the picture's units into pixels on a surface SMOOTH times bigger,
    after turning the bunch by angle degrees around the knot and lifting it."""

    def __init__(self, scale: float, angle: float = 0.0, lift: float = 0.0) -> None:
        self.unit = scale * SMOOTH
        self.cos = math.cos(math.radians(angle))
        self.sin = math.sin(math.radians(angle))
        self.lift = lift

    def __call__(self, point: Point, around: Point | None = None, grow: float = 1.0) -> Point:
        x, y = point
        if around is not None:
            x, y = around[0] + (x - around[0]) * grow, around[1] + (y - around[1]) * grow
        dx, dy = x - KNOT[0], y - KNOT[1]
        x = KNOT[0] + dx * self.cos - dy * self.sin
        y = KNOT[1] + dx * self.sin + dy * self.cos - self.lift
        return ((x - VIEW[0]) * self.unit, (y - VIEW[1]) * self.unit)

    def all(self, points: list[Point], around: Point | None = None, grow: float = 1.0) -> list[Point]:
        return [self(point, around, grow) for point in points]


def draw_balloon(surface: pygame.Surface, pen: Pen, balloon: Balloon, grow: float = 1.0) -> None:
    center = (balloon.x, balloon.y)
    edge = mix(balloon.color, BLACK, 0.2)
    outline = pen.all(body(balloon.x, balloon.y), center, grow)
    triangle = pen.all(knot(balloon.x, balloon.y), center, grow)
    for shape in (triangle, outline):
        pygame.draw.polygon(surface, balloon.color, shape)
        pygame.draw.polygon(surface, edge, shape, max(1, round(pen.unit * grow)))
    pygame.draw.polygon(surface, mix(balloon.color, theme.WHITE, 0.45), pen.all(shine(balloon.x, balloon.y), center, grow))


def picture_size(scale: float) -> tuple[int, int]:
    return round(VIEW[2] * scale), round(VIEW[3] * scale)


def draw_bunch(surface: pygame.Surface, rect: pygame.Rect, misses: int, won: bool, clock: float, popped_at: dict[int, float]) -> None:
    """Draws the balloons into rect, over the board. misses is how many wrong
    letters there were, and popped_at says when each popped balloon popped."""
    scale = min(rect.width / VIEW[2], rect.height / VIEW[3])
    if scale <= 0:
        return
    size = picture_size(scale)
    angle = -2 + 4 * swing(clock, SWAY_SECONDS)
    lift = 8 * swing(clock, RISE_SECONDS) if won else 0.0
    pen = Pen(scale, angle, lift)
    # Transparent around the shapes: scaling down shifts colors a little, and
    # that would show as a box on the board.
    big = ui.canvas(size, SMOOTH, theme.BOARD)

    def age(index: int) -> float | None:
        """Seconds since the balloon popped, or None if it hasn't."""
        if misses < BALLOONS[index].pops_at:
            return None
        return clock - popped_at.get(index, -math.inf)

    for index, balloon in enumerate(BALLOONS):
        popped = age(index)
        shown = 1.0 if popped is None else 1 - theme.ease_out(popped / STRING_FADE_SECONDS)
        if shown > 0:
            thick_line(big, mix(theme.BOARD, STRING, shown), pen.all(string(balloon.x, balloon.y)), 1.25 * pen.unit)
    for ribbon in RIBBON:
        thick_line(big, theme.WHITE, pen.all(ribbon), 2 * pen.unit)
    for loop in BOW:
        pygame.draw.polygon(big, theme.WHITE, pen.all(loop))

    for index, balloon in enumerate(BALLOONS):
        popped = age(index)
        if popped is None:
            draw_balloon(big, pen, balloon)
            continue
        if popped < POP_SECONDS:
            grow, alpha = pop(popped)
            layer = pygame.Surface(big.get_size(), pygame.SRCALPHA)
            draw_balloon(layer, pen, balloon, grow)
            layer.set_alpha(round(255 * alpha))
            big.blit(layer, (0, 0))
        if popped < SPARK_SECONDS:
            t = theme.ease_out(popped / SPARK_SECONDS)
            grow = 0.6 + 0.7 * t
            color = mix(theme.BOARD, balloon.color, 1 - t)
            center = (balloon.x, balloon.y)
            for dx, dy in SPARKS:
                start = pen((balloon.x + dx * 16, balloon.y + dy * 16), center, grow)
                end = pen((balloon.x + dx * 27, balloon.y + dy * 27), center, grow)
                thick_line(big, color, [start, end], 3 * pen.unit)

    image = ui.scale_down(big, size)
    surface.blit(image, image.get_rect(center=rect.center))


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """Three balloons over a word with one letter still to find, in a square
    64 units across."""
    unit = rect.width / 64
    # Transparent around the shapes, so the icon's rounded corners show.
    big = ui.canvas(rect.size, SMOOTH, theme.BOARD)
    k = unit * SMOOTH

    def at(x: float, y: float) -> Point:
        return (x * k, y * k)

    balloons = [(19, 15, theme.RED), (45, 15, theme.BLUE), (32, 11, theme.YELLOW)]
    for x, y, _ in balloons:
        points = quadratic((x, y + 10), (x + (32 - x) * 0.25, y + 18), (32, 35))
        thick_line(big, mix(theme.BOARD, theme.WHITE, 0.6), [at(*point) for point in points], k)
    for x, y, color in balloons:
        pygame.draw.ellipse(big, color, pygame.Rect(round((x - 8.5) * k), round((y - 10) * k), round(17 * k), round(20 * k)))
    for index, letter in enumerate(["C", "", "T"]):
        x = 8 + index * 17
        fill = mix(theme.BOARD, theme.WHITE, 0.16 if letter else 0.06)
        pygame.draw.rect(big, fill, pygame.Rect(round(x * k), round(39 * k), round(14 * k), round(18 * k)), border_radius=round(2.5 * k))
        pygame.draw.rect(big, theme.WHITE, pygame.Rect(round(x * k), round(55 * k), round(14 * k), round(2 * k)))
    image = ui.scale_down(big, rect.size)
    surface.blit(image, rect)
    # Letters are drawn at their own size, for sharp text.
    for index, letter in enumerate(["C", "", "T"]):
        if letter:
            x = rect.x + (8 + index * 17 + 7) * unit
            ui.text(surface, letter, round(13 * unit), theme.WHITE, (round(x), round(rect.y + 48 * unit)), "center", bold=True)
