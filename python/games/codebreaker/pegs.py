"""How each color looks, and the words for colors and codes on the screen."""

from __future__ import annotations

import functools
import math
from typing import Callable

import pygame

from games.shared import theme

#: The white of the web version's pegs, and the gray of the star drawn on them.
WHITE = (242, 245, 247)
WHITE_INK = (91, 102, 111)

NAMES = ["red", "yellow", "blue", "green", "purple", "white"]
FILLS = [*theme.PIECES, (WHITE, WHITE_INK)]

#: Each color also has its own symbol, so color is never the only cue. They
#: are drawn on a peg 24 units across, as in the web version.
PLUS = [(10.2, 5.2), (13.8, 5.2), (13.8, 10.2), (18.8, 10.2), (18.8, 13.8), (13.8, 13.8),
        (13.8, 18.8), (10.2, 18.8), (10.2, 13.8), (5.2, 13.8), (5.2, 10.2), (10.2, 10.2)]
STAR = [(12, 5.2), (13.82, 10.09), (19.04, 10.31), (14.95, 13.56), (16.35, 18.59),
        (12, 15.7), (7.65, 18.59), (9.05, 13.56), (4.96, 10.31), (10.18, 10.09)]
SYMBOLS: list[list[tuple[float, float]] | None] = [
    None,  # red: a round dot, drawn as a circle
    [(12, 4.8), (19.2, 12), (12, 19.2), (4.8, 12)],
    [(7.2, 7.2), (16.8, 7.2), (16.8, 16.8), (7.2, 16.8)],
    [(12, 4.6), (18.6, 16.2), (5.4, 16.2)],
    PLUS,
    STAR,
]

#: Shapes are drawn this many times bigger, then scaled down, for smooth edges.
SMOOTH = 4


def is_color(color) -> bool:
    return isinstance(color, int) and 0 <= color < len(NAMES)


def color_name(color) -> str:
    return NAMES[color] if is_color(color) else f"color {color}"


def describe_code(code) -> str:
    """Such as "red, blue, blue, white"."""
    return ", ".join(color_name(color) for color in code)


def smooth(size: tuple[int, int], draw: Callable[[pygame.Surface, float], None]) -> pygame.Surface:
    """A picture drawn by draw(surface, unit) at SMOOTH times the size and scaled
    down. unit is one 24th of the width."""
    big = pygame.Surface((size[0] * SMOOTH, size[1] * SMOOTH), pygame.SRCALPHA)
    draw(big, size[0] * SMOOTH / 24)
    return pygame.transform.smoothscale(big, size)


@functools.cache
def peg_image(color: int, size: int) -> pygame.Surface:
    """A round peg size pixels across, with its color's symbol on it, plus one
    pixel around it for its edge. A number that isn't a color gets a blank peg."""
    outer = size + 2

    def draw(surface: pygame.Surface, _unit: float) -> None:
        # A 24th of the peg, not of the picture, which has room for the edge.
        peg_unit = size * SMOOTH / 24
        middle = (surface.get_width() / 2, surface.get_height() / 2)
        fill, ink = FILLS[color] if is_color(color) else (theme.BOARD_LINE, None)
        pygame.draw.circle(surface, fill, middle, 12 * peg_unit)
        edge = pygame.Surface(surface.get_size(), pygame.SRCALPHA)
        pygame.draw.circle(edge, (0, 0, 0, 46), middle, 12.5 * peg_unit, width=max(1, round(peg_unit)))
        surface.blit(edge, (0, 0))
        if ink is None:
            return
        left = middle[0] - 12 * peg_unit
        top = middle[1] - 12 * peg_unit
        points = SYMBOLS[color]
        if points is None:
            pygame.draw.circle(surface, ink, middle, 5.5 * peg_unit)
        else:
            pygame.draw.polygon(surface, ink, [(left + x * peg_unit, top + y * peg_unit) for x, y in points])

    return smooth((outer, outer), draw)


def draw_peg(surface: pygame.Surface, color, center, size: int, alpha: float = 1.0, scale: tuple[float, float] = (1.0, 1.0)) -> None:
    """Draws a peg size pixels across around center, faded to alpha and squeezed by scale."""
    if size <= 0 or alpha <= 0 or scale[0] <= 0.01 or scale[1] <= 0.01:
        return
    image = peg_image(color if is_color(color) else -1, size)
    if scale != (1.0, 1.0):
        width = max(1, round(image.get_width() * scale[0]))
        height = max(1, round(image.get_height() * scale[1]))
        image = pygame.transform.smoothscale(image, (width, height))
    if alpha < 1:
        image = image.copy()
        image.set_alpha(round(255 * alpha))
    surface.blit(image, image.get_rect(center=(round(center[0]), round(center[1]))))


def thick_line(surface: pygame.Surface, color, points, width: float) -> None:
    """A line through points with round ends and corners."""
    for start, end in zip(points, points[1:]):
        pygame.draw.line(surface, color, start, end, max(1, round(width)))
    for point in points:
        pygame.draw.circle(surface, color, point, width / 2)


@functools.cache
def lock_image(is_open: bool, color, size: int) -> pygame.Surface:
    """The padlock in front of the hidden code, open once the code shows."""

    def draw(surface: pygame.Surface, unit: float) -> None:
        end = 2 * math.pi - math.atan2(1.7, 3.6) if is_open else 2 * math.pi
        arc = [(12 + 4 * math.cos(angle), 7.5 + 4 * math.sin(angle)) for angle in (math.pi + (end - math.pi) * k / 16 for k in range(17))]
        shackle = [(8, 11), (8, 7.5), *arc] + ([] if is_open else [(16, 11)])
        thick_line(surface, color, [(x * unit, y * unit) for x, y in shackle], 2 * unit)
        pygame.draw.rect(surface, color, pygame.Rect(5.5 * unit, 11 * unit, 13 * unit, 9 * unit), border_radius=round(2 * unit))

    return smooth((size, size), draw)


@functools.cache
def back_image(color, size: int) -> pygame.Surface:
    """A backspace key with a cross on it, for taking a peg back."""

    def draw(surface: pygame.Surface, unit: float) -> None:
        corner = [(19 + 1.5 * math.sin(a), 7 - 1.5 * math.cos(a)) for a in (math.pi / 2 * k / 4 for k in range(5))]
        lower = [(19 + 1.5 * math.cos(a), 17 + 1.5 * math.sin(a)) for a in (math.pi / 2 * k / 4 for k in range(5))]
        outline = [(9, 5.5), *corner, *lower, (9, 18.5), (3.5, 12), (9, 5.5)]
        width = 1.8 * unit
        thick_line(surface, color, [(x * unit, y * unit) for x, y in outline], width)
        thick_line(surface, color, [(11.5 * unit, 9.5 * unit), (16.5 * unit, 14.5 * unit)], width)
        thick_line(surface, color, [(16.5 * unit, 9.5 * unit), (11.5 * unit, 14.5 * unit)], width)

    return smooth((size, size), draw)
