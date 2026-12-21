"""The players' symbols, the badges beside their names, and the icon, drawn
smoothly: blue claims boxes with a circle and red with a triangle, so color is
never the only cue."""

from __future__ import annotations

import functools

import pygame

from games.shared import theme
from games.shared.theme import mix

#: Shapes are drawn this many times bigger, then scaled down, for smooth edges.
SMOOTH = 4
#: The web version's --white: the dots, and lines nobody owns.
DOT = (242, 245, 247)
COLORS = {"blue": (theme.BLUE, theme.BLUE_INK), "red": (theme.RED, theme.RED_INK)}


def draw_symbol(surface: pygame.Surface, player: str, color, center, size: float) -> None:
    """A player's symbol, laid out as the web version's 24 x 24 picture
    scaled to size: a circle for blue, a triangle for red."""
    cx, cy = center
    unit = size / 24
    if player == "blue":
        pygame.draw.circle(surface, color, (cx, cy), 7 * unit)
    else:
        points = [(12, 4.5), (20.5, 19), (3.5, 19)]
        pygame.draw.polygon(surface, color, [(cx + (x - 12) * unit, cy + (y - 12) * unit) for x, y in points])


@functools.lru_cache(maxsize=8)
def badge_image(player: str, size: int) -> pygame.Surface:
    """A player's symbol on a square in their color, for the names at the top."""
    big = pygame.Surface((size * SMOOTH, size * SMOOTH), pygame.SRCALPHA)
    fill, ink = COLORS.get(player, COLORS["blue"])
    big.fill((*fill, 0))
    unit = size * SMOOTH / 24
    pygame.draw.rect(big, fill, big.get_rect(), border_radius=round(5 * unit))
    draw_symbol(big, player, ink, (12 * unit, 12 * unit), 24 * unit * 0.65)
    return pygame.transform.smoothscale(big, (size, size))


# The icon: two boxes claimed, one by each player, and the last line of a
# third box about to be drawn.
ICON_ACROSS = [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2)]
ICON_DOWN = [(0, 0), (1, 0), (2, 0), (0, 1), (2, 1)]


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """The web version's 64 x 64 icon, scaled to rect."""
    size = rect.width * SMOOTH
    big = pygame.Surface((size, size), pygame.SRCALPHA)
    big.fill((*theme.BOARD, 0))
    unit = size / 64

    def at(n: float) -> float:
        return (10 + n * 22) * unit

    for x, color in [(13, theme.BLUE), (35, theme.RED)]:
        pygame.draw.rect(big, color, pygame.Rect(round(x * unit), round(13 * unit), round(16 * unit), round(16 * unit)), border_radius=round(2.5 * unit))
    pygame.draw.circle(big, theme.BLUE_INK, (21 * unit, 21 * unit), 4.2 * unit)
    pygame.draw.polygon(big, theme.RED_INK, [(43 * unit, 16.5 * unit), (47.5 * unit, 25 * unit), (38.5 * unit, 25 * unit)])
    width = 2.6 * unit

    def stroke(start, end, color) -> None:
        (x1, y1), (x2, y2) = start, end
        line = pygame.Rect(0, 0, 0, 0)
        line.width = round(abs(x2 - x1) + width)
        line.height = round(abs(y2 - y1) + width)
        line.center = (round((x1 + x2) / 2), round((y1 + y2) / 2))
        pygame.draw.rect(big, color, line, border_radius=round(width / 2))

    for col, row in ICON_ACROSS:
        stroke((at(col), at(row)), (at(col + 1), at(row)), DOT)
    for col, row in ICON_DOWN:
        stroke((at(col), at(row)), (at(col), at(row + 1)), DOT)
    stroke((at(1), at(1)), (at(1), at(2)), mix(theme.BOARD, theme.BLUE, 0.6))
    for row in range(3):
        for col in range(3):
            pygame.draw.circle(big, DOT, (at(col), at(row)), 3 * unit)
    surface.blit(pygame.transform.smoothscale(big, rect.size), rect.topleft)
