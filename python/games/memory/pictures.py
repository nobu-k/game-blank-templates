"""What the picture numbers look like: each one a shape and a color. No two
pictures have the same shape, so color is never the only cue.

The first five are the shared piece symbols. The rest are drawn here, from
outlines in a 24 x 24 box, the same as in the web version.
"""

from __future__ import annotations

import functools
import math
from typing import NamedTuple

import pygame

from games.shared import theme, ui

RED, YELLOW, BLUE, GREEN, PURPLE = range(5)
COLOR_NAMES = ["red", "yellow", "blue", "green", "purple"]

#: Outlines in a 24 x 24 box, as in the web version's SVG paths.
OUTLINES = {
    "star": ((12.0, 3.3), (14.29, 9.74), (21.13, 9.93), (15.71, 14.11), (17.64, 20.67), (12.0, 16.8), (6.36, 20.67), (8.29, 14.11), (2.87, 9.93), (9.71, 9.74)),
    "heart": ((12.0, 20.5), (11.03, 19.76), (9.96, 18.92), (8.84, 17.99), (7.71, 16.97), (6.63, 15.86), (5.63, 14.68), (4.77, 13.41), (4.1, 12.07), (3.66, 10.67), (3.5, 9.2), (3.61, 8.15), (3.97, 7.16), (4.56, 6.29), (5.34, 5.59), (6.27, 5.1), (7.3, 4.85), (8.35, 4.85), (9.37, 5.12), (10.29, 5.62), (11.07, 6.33), (11.65, 7.21), (12.0, 8.2), (12.35, 7.21), (12.93, 6.33), (13.71, 5.62), (14.63, 5.12), (15.65, 4.85), (16.7, 4.85), (17.73, 5.1), (18.66, 5.59), (19.44, 6.29), (20.03, 7.16), (20.39, 8.15), (20.5, 9.2), (20.34, 10.67), (19.9, 12.07), (19.23, 13.41), (18.37, 14.68), (17.38, 15.86), (16.29, 16.97), (15.16, 17.99), (14.04, 18.92), (12.97, 19.76)),
    "moon": ((10.4, 4.07), (8.32, 4.62), (6.45, 5.67), (4.89, 7.15), (3.76, 8.98), (3.13, 11.04), (3.03, 13.18), (3.47, 15.29), (4.43, 17.21), (5.84, 18.84), (7.61, 20.05), (9.63, 20.79), (11.77, 20.99), (13.89, 20.66), (15.86, 19.8), (17.55, 18.47), (18.86, 16.76), (19.69, 14.78), (18.02, 15.51), (16.22, 15.8), (14.41, 15.62), (12.7, 15.0), (11.2, 13.97), (10.0, 12.59), (9.2, 10.96), (8.82, 9.18), (8.9, 7.36), (9.44, 5.62)),
    "hexagon": ((12.0, 2.8), (19.97, 7.4), (19.97, 16.6), (12.0, 21.2), (4.03, 16.6), (4.03, 7.4)),
    "drop": ((12.0, 2.8), (11.28, 3.9), (10.45, 5.03), (9.56, 6.18), (8.66, 7.36), (7.78, 8.55), (6.96, 9.76), (6.25, 10.97), (5.7, 12.18), (5.33, 13.39), (5.2, 14.6), (5.43, 16.36), (6.11, 18.0), (7.19, 19.41), (8.6, 20.49), (10.24, 21.17), (12.0, 21.4), (13.76, 21.17), (15.4, 20.49), (16.81, 19.41), (17.89, 18.0), (18.57, 16.36), (18.8, 14.6), (18.67, 13.39), (18.3, 12.18), (17.75, 10.97), (17.04, 9.76), (16.23, 8.55), (15.34, 7.36), (14.44, 6.18), (13.55, 5.03), (12.72, 3.9)),
    "lightning bolt": ((14.0, 2.5), (5.0, 13.5), (11.2, 13.5), (9.5, 21.5), (19.0, 10.0), (12.7, 10.0)),
    "cross": ((7.05, 3.5), (12.0, 8.45), (16.95, 3.5), (20.5, 7.05), (15.55, 12.0), (20.5, 16.95), (16.95, 20.5), (12.0, 15.55), (7.05, 20.5), (3.5, 16.95), (8.45, 12.0), (3.5, 7.05)),
    "arrow": ((12.0, 2.5), (20.5, 11.0), (15.25, 11.0), (15.25, 21.5), (8.75, 21.5), (8.75, 11.0), (3.5, 11.0)),
    "leaf": ((4.0, 20.0), (4.16, 17.24), (4.66, 14.69), (5.47, 12.35), (6.61, 10.26), (8.06, 8.44), (9.83, 6.9), (11.91, 5.66), (14.3, 4.75), (17.0, 4.19), (20.0, 4.0), (19.81, 7.0), (19.25, 9.7), (18.34, 12.09), (17.1, 14.17), (15.56, 15.94), (13.74, 17.39), (11.65, 18.53), (9.31, 19.34), (6.76, 19.84)),
    "crown": ((3.0, 19.0), (3.0, 7.5), (7.75, 11.75), (12.0, 4.5), (16.25, 11.75), (21.0, 7.5), (21.0, 19.0)),
    "house": ((12.0, 3.0), (21.5, 11.5), (19.0, 11.5), (19.0, 20.5), (14.0, 20.5), (14.0, 15.5), (10.0, 15.5), (10.0, 20.5), (5.0, 20.5), (5.0, 11.5), (2.5, 11.5)),
}

#: Circles in the same box: (x, y, radius).
CLOVER = ((12.0, 7.8, 4.4), (16.2, 12.0, 4.4), (12.0, 16.2, 4.4), (7.8, 12.0, 4.4))
RING = (12.0, 12.0, 8.5, 4.0)

SYMBOLS = ("circle", "diamond", "square", "triangle", "plus")


class Picture(NamedTuple):
    name: str
    color: int


PICTURES = [
    Picture("circle", RED),
    Picture("diamond", YELLOW),
    Picture("square", BLUE),
    Picture("triangle", GREEN),
    Picture("plus", PURPLE),
    Picture("star", YELLOW),
    Picture("heart", RED),
    Picture("moon", BLUE),
    Picture("hexagon", PURPLE),
    Picture("ring", GREEN),
    Picture("drop", BLUE),
    Picture("lightning bolt", YELLOW),
    Picture("cross", RED),
    Picture("clover", GREEN),
    Picture("arrow", PURPLE),
    Picture("leaf", GREEN),
    Picture("crown", YELLOW),
    Picture("house", RED),
]


def picture_of(picture) -> Picture:
    """The picture for a number, or the first one for a number that has none."""
    if isinstance(picture, int) and 0 <= picture < len(PICTURES):
        return PICTURES[picture]
    return PICTURES[0]


def name_of(picture) -> str:
    each = picture_of(picture)
    return f"{COLOR_NAMES[each.color]} {each.name}"


#: The part of a card the picture's 24 x 24 box takes up, as on the web.
BOX = 0.68
#: How far the outline goes out, in the box's units.
OUTLINE = 1.25
#: Drawn this many times bigger, then scaled down, for smooth edges.
SMOOTH = 4


def _draw_shape(surface: pygame.Surface, name: str, color, box: pygame.Rect, offset: tuple[float, float]) -> None:
    """One shape in one color, moved by offset."""
    unit = box.width / 24
    ox, oy = box.x + offset[0], box.y + offset[1]

    def point(x: float, y: float) -> tuple[float, float]:
        return (ox + x * unit, oy + y * unit)

    if name in SYMBOLS:
        # The shared symbols fill about half of their square; this one is sized like the web's.
        side = box.width / BOX * 0.82
        square = pygame.Rect(0, 0, round(side), round(side))
        square.center = (round(box.centerx + offset[0]), round(box.centery + offset[1]))
        ui.symbol(surface, name, color, square)
    elif name == "clover":
        for x, y, radius in CLOVER:
            pygame.draw.circle(surface, color, point(x, y), radius * unit)
    elif name == "ring":
        x, y, outer, inner = RING
        pygame.draw.circle(surface, color, point(x, y), outer * unit, width=max(1, round((outer - inner) * unit)))
    else:
        pygame.draw.polygon(surface, color, [point(x, y) for x, y in OUTLINES[name]])


@functools.lru_cache(maxsize=256)
def picture_surface(picture: int, size: int) -> pygame.Surface:
    """The picture with its outline, for a card size pixels wide, on a clear background."""
    each = picture_of(picture)
    fill, ink = theme.PIECES[each.color]
    big = pygame.Surface((size * SMOOTH, size * SMOOTH), pygame.SRCALPHA)
    side = round(size * SMOOTH * BOX)
    box = pygame.Rect(0, 0, side, side)
    box.center = big.get_rect().center
    unit = side / 24
    # The outline goes under the fill, so only its outer half shows.
    rounds = 16
    for step in range(rounds):
        angle = math.tau * step / rounds
        offset = (math.cos(angle) * OUTLINE * unit, math.sin(angle) * OUTLINE * unit)
        _draw_shape(big, each.name, ink, box, offset)
    _draw_shape(big, each.name, fill, box, (0, 0))
    return pygame.transform.smoothscale(big, (size, size))


def draw_picture(surface: pygame.Surface, picture: int, rect: pygame.Rect) -> None:
    """Draws the picture into rect, squeezed to rect's width if it is narrower than tall."""
    image = picture_surface(picture, rect.height)
    if rect.width != rect.height:
        image = pygame.transform.smoothscale(image, (max(1, rect.width), rect.height))
    surface.blit(image, rect)
