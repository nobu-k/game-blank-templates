"""How Falling Blocks looks: the blocks with their marks, the outline where a
piece will land, the icons on the buttons, and the icon in the list of games.
Drawn four times as big and scaled down, so the edges are smooth."""

from __future__ import annotations

import functools
import math

import pygame

from games.shared import theme

SCALE = 4

Color = tuple[int, int, int]


def mix(a: Color, b: Color, amount: float) -> Color:
    """amount of a and the rest of b, like CSS color-mix()."""
    return tuple(round(x * amount + y * (1 - amount)) for x, y in zip(a, b))  # type: ignore[return-value]


#: The web version's --white, a little softer than pure white.
SOFT_WHITE: Color = (242, 245, 247)

#: Each shape's color, and a darker ink for its mark.
COLORS: dict[str, tuple[Color, Color]] = {
    "I": (theme.PURPLE, theme.PURPLE_INK),
    "O": (theme.BLUE, theme.BLUE_INK),
    "T": (theme.YELLOW, theme.YELLOW_INK),
    "S": (theme.RED, theme.RED_INK),
    "Z": (theme.GREEN, theme.GREEN_INK),
    "J": (SOFT_WHITE, mix(theme.BOARD, SOFT_WHITE, 0.55)),
    "L": (mix(theme.BLUE, theme.GREEN, 0.45), mix(theme.BLUE_INK, theme.GREEN_INK, 0.45)),
}

#: The well: the board with 2.5% white over it, and lines between the columns.
WELL = mix(theme.WHITE, theme.BOARD, 0.025)
WELL_LINE = mix(theme.WHITE, WELL, 0.05)


def dull(color: Color, amount: float) -> Color:
    """CSS saturate(0.25) brightness(0.65), amount of the way: blocks after the end."""
    r, g, b = color
    s = 0.25
    filtered = (
        ((0.213 + 0.787 * s) * r + (0.715 - 0.715 * s) * g + (0.072 - 0.072 * s) * b) * 0.65,
        ((0.213 - 0.213 * s) * r + (0.715 + 0.285 * s) * g + (0.072 - 0.072 * s) * b) * 0.65,
        ((0.213 - 0.213 * s) * r + (0.715 - 0.715 * s) * g + (0.072 + 0.928 * s) * b) * 0.65,
    )
    return tuple(round(min(255, x * amount + y * (1 - amount))) for x, y in zip(filtered, color))  # type: ignore[return-value]


def brighten(color: Color, factor: float) -> Color:
    return tuple(round(min(255, value * factor)) for value in color)  # type: ignore[return-value]


def draw_mark(surface: pygame.Surface, shape: str, color: Color, box: pygame.Rect) -> None:
    """The shape's own mark, drawn in a 24 by 24 grid stretched over box."""
    unit = box.width / 24

    def at(x: float, y: float) -> tuple[float, float]:
        return (box.x + x * unit, box.y + y * unit)

    def polygon(points: list[tuple[float, float]]) -> None:
        pygame.draw.polygon(surface, color, [at(x, y) for x, y in points])

    if shape == "I":  # A plus
        polygon([(9.6, 5), (14.4, 5), (14.4, 9.6), (19, 9.6), (19, 14.4), (14.4, 14.4), (14.4, 19), (9.6, 19), (9.6, 14.4), (5, 14.4), (5, 9.6), (9.6, 9.6)])
    elif shape == "O":  # A square
        polygon([(6.5, 6.5), (17.5, 6.5), (17.5, 17.5), (6.5, 17.5)])
    elif shape == "T":  # A diamond
        polygon([(12, 4.5), (19.5, 12), (12, 19.5), (4.5, 12)])
    elif shape == "S":  # A dot
        pygame.draw.circle(surface, color, at(12, 12), 6.2 * unit)
    elif shape == "Z":  # A triangle
        polygon([(12, 5), (19.5, 18.5), (4.5, 18.5)])
    elif shape == "J":  # A cross
        polygon([(7.6, 5.2), (12, 9.6), (16.4, 5.2), (18.8, 7.6), (14.4, 12), (18.8, 16.4), (16.4, 18.8), (12, 14.4), (7.6, 18.8), (5.2, 16.4), (9.6, 12), (5.2, 7.6)])
    elif shape == "L":  # A ring
        pygame.draw.circle(surface, color, at(12, 12), 7.2 * unit, width=max(1, round(3.6 * unit)))


@functools.lru_cache(maxsize=512)
def block(shape: str, size: int, fill: Color, ink: Color, light: Color) -> pygame.Surface:
    """One square of a piece, size pixels across, with its shape's mark."""
    big = size * SCALE
    canvas = pygame.Surface((big, big), pygame.SRCALPHA)
    radius = round(big * 0.18)
    whole = canvas.get_rect()
    pygame.draw.rect(canvas, fill, whole, border_radius=radius)
    # A light edge along the top and a dark one along the bottom.
    edge = max(1, round(big * 0.09 * (size + 2) / size))
    for color, offset in [((*light, 71), edge), ((0, 0, 0, 41), -edge)]:
        layer = pygame.Surface((big, big), pygame.SRCALPHA)
        pygame.draw.rect(layer, color, whole, border_radius=radius)
        pygame.draw.rect(layer, (0, 0, 0, 0), whole.move(0, offset), border_radius=radius)
        canvas.blit(layer, (0, 0))
    mark = pygame.Rect(0, 0, round(big * 0.56), round(big * 0.56))
    mark.center = whole.center
    draw_mark(canvas, shape, ink, mark)
    return pygame.transform.smoothscale(canvas, (size, size))


def block_for(shape: str, size: int, dullness: float = 0.0, brightness: float = 1.0) -> pygame.Surface:
    fill, ink = COLORS[shape]
    light = theme.WHITE
    if dullness > 0:
        # In steps, so a fading well doesn't make hundreds of pictures.
        amount = round(dullness * 8) / 8
        fill, ink, light = dull(fill, amount), dull(ink, amount), dull(light, amount)
    if brightness != 1.0:
        fill, ink, light = brighten(fill, brightness), brighten(ink, brightness), brighten(light, brightness)
    return block(shape, max(1, size), fill, ink, light)


@functools.lru_cache(maxsize=32)
def ghost(shape: str, size: int) -> pygame.Surface:
    """The outline that shows where the piece will land."""
    big = size * SCALE
    canvas = pygame.Surface((big, big), pygame.SRCALPHA)
    fill, _ = COLORS[shape]
    pygame.draw.rect(canvas, (*fill, 128), canvas.get_rect(), width=2 * SCALE, border_radius=round(big * 0.18))
    return pygame.transform.smoothscale(canvas, (size, size))


def stroke(surface: pygame.Surface, points: list[tuple[float, float]], color, width: float) -> None:
    """A line through points with round ends and corners."""
    half = width / 2
    for (x1, y1), (x2, y2) in zip(points, points[1:]):
        length = math.hypot(x2 - x1, y2 - y1) or 1
        nx, ny = -(y2 - y1) / length * half, (x2 - x1) / length * half
        pygame.draw.polygon(surface, color, [(x1 + nx, y1 + ny), (x2 + nx, y2 + ny), (x2 - nx, y2 - ny), (x1 - nx, y1 - ny)])
    for point in points:
        pygame.draw.circle(surface, color, point, half)


def arc(cx: float, cy: float, r: float, start: float, end: float, steps: int = 40) -> list[tuple[float, float]]:
    """Points on a circle from angle start to end, in degrees, clockwise on the screen."""
    return [
        (cx + r * math.cos(math.radians(start + (end - start) * i / steps)), cy + r * math.sin(math.radians(start + (end - start) * i / steps)))
        for i in range(steps + 1)
    ]


@functools.lru_cache(maxsize=16)
def arrow(direction: str, size: int, color: Color) -> pygame.Surface:
    """An arrow like ← for the list of keys, size pixels square: not every
    font has arrows."""
    big = size * SCALE
    unit = big / 12
    canvas = pygame.Surface((big, big), pygame.SRCALPHA)
    # Pointing left; turned for the other directions.
    lines = [[(1.5, 6), (10.5, 6)], [(5, 2.5), (1.5, 6), (5, 9.5)]]
    turn = {"left": lambda x, y: (x, y), "right": lambda x, y: (12 - x, y), "up": lambda x, y: (y, x), "down": lambda x, y: (y, 12 - x)}[direction]
    for line in lines:
        stroke(canvas, [tuple(value * unit for value in turn(x, y)) for x, y in line], color, 1.3 * unit)
    return pygame.transform.smoothscale(canvas, (size, size))


#: The lines of each button's icon, in a 24 by 24 grid.
PAD_ICONS: dict[str, list[list[tuple[float, float]]]] = {
    "left": [[(14.5, 5.5), (8, 12), (14.5, 18.5)]],
    "rotate": [arc(12, 12, 6.5, 0, 313.8), [(17, 3.5), (17, 7.7), (12.8, 7.7)]],
    "right": [[(9.5, 5.5), (16, 12), (9.5, 18.5)]],
    "down": [[(5.5, 9.5), (12, 16), (18.5, 9.5)]],
    "drop": [[(6, 5.5), (12, 11.5), (18, 5.5)], [(6, 11.5), (12, 17.5), (18, 11.5)], [(5, 20.5), (19, 20.5)]],
}


@functools.lru_cache(maxsize=32)
def pad_icon(action: str, size: int, color: Color) -> pygame.Surface:
    big = size * SCALE
    unit = big / 24
    canvas = pygame.Surface((big, big), pygame.SRCALPHA)
    for line in PAD_ICONS[action]:
        stroke(canvas, [(x * unit, y * unit) for x, y in line], color, 2.5 * unit)
    return pygame.transform.smoothscale(canvas, (size, size))


#: The icon: a piece on its way down to a pile with a gap it fits in, as
#: column, row and color, in a well five blocks wide.
ICON_BLOCKS = [
    (1, 0, theme.YELLOW),
    (2, 0, theme.YELLOW),
    (3, 0, theme.YELLOW),
    (2, 1, theme.YELLOW),
    (0, 3, theme.RED),
    (0, 4, theme.RED),
    (1, 4, theme.BLUE),
    (3, 4, theme.GREEN),
    (4, 2, theme.PURPLE),
    (4, 3, theme.PURPLE),
    (4, 4, theme.PURPLE),
]


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """The web version's icon, in a 64 by 64 box."""
    unit = rect.width * SCALE / 64
    canvas = pygame.Surface((rect.width * SCALE, rect.height * SCALE), pygame.SRCALPHA)
    for col, row, color in ICON_BLOCKS:
        square = pygame.Rect(round((5 + col * 11) * unit), round((5 + row * 11) * unit), round(10 * unit), round(10 * unit))
        pygame.draw.rect(canvas, color, square, border_radius=round(2 * unit))
    surface.blit(pygame.transform.smoothscale(canvas, rect.size), rect)
