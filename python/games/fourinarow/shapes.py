"""The discs and the icon, drawn smoothly. Red discs are round and yellow ones
square, so they differ in shape, not only in color."""

from __future__ import annotations

import functools

import pygame

from games.shared import theme
from games.shared.theme import mix

#: Shapes are drawn this many times bigger, then scaled down, for smooth edges.
SMOOTH = 4

#: Each disc's color, and the darker ink for the mark on it.
COLORS = {"red": (theme.RED, theme.RED_INK), "yellow": (theme.YELLOW, theme.YELLOW_INK)}


def rounded(surface: pygame.Surface, color, unit: float, start: float, end: float, radius: float) -> None:
    """A rounded square from start to end on both axes, in the web version's 24 x 24 units."""
    left = round(start * unit)
    size = round(end * unit) - left
    pygame.draw.rect(surface, color, pygame.Rect(left, left, size, size), border_radius=max(0, round(radius * unit)))


def draw_disc_shape(surface: pygame.Surface, disc: str, size: int, lit: bool = False) -> None:
    """Draws disc into the square (0, 0, size, size), laid out as the web
    version's 24 x 24 picture. A lit disc has a white edge."""
    body, ink = COLORS.get(disc, COLORS["red"])
    unit = size / 24
    center = (12 * unit, 12 * unit)
    if disc == "red":
        if lit:
            pygame.draw.circle(surface, theme.WHITE, center, 10.75 * unit)
        pygame.draw.circle(surface, body, center, (9.25 if lit else 10) * unit)
        pygame.draw.circle(surface, ink, center, 5.875 * unit)
        pygame.draw.circle(surface, body, center, 4.125 * unit)
    else:
        if lit:
            rounded(surface, theme.WHITE, unit, 2.0, 22.0, 5.25)
            rounded(surface, body, unit, 3.5, 20.5, 3.75)
        else:
            rounded(surface, body, unit, 2.75, 21.25, 4.5)
        rounded(surface, ink, unit, 6.625, 17.375, 2.375)
        rounded(surface, body, unit, 8.375, 15.625, 0.625)


@functools.lru_cache(maxsize=32)
def disc_image(disc: str, size: int, lit: bool = False) -> pygame.Surface:
    """A disc on a see-through square of size pixels."""
    big = pygame.Surface((size * SMOOTH, size * SMOOTH), pygame.SRCALPHA)
    big.fill((*COLORS.get(disc, COLORS["red"])[0], 0))
    draw_disc_shape(big, disc, size * SMOOTH, lit)
    return pygame.transform.smoothscale(big, (size, size))


def blit_disc(surface: pygame.Surface, disc: str, center, size: int, opacity: float = 1.0, lit: bool = False) -> None:
    """Draws a disc centered on center, see-through as much as opacity says."""
    if opacity <= 0 or size <= 0:
        return
    image = disc_image(disc, size, lit)
    image.set_alpha(round(255 * min(opacity, 1.0)))
    surface.blit(image, image.get_rect(center=(round(center[0]), round(center[1]))))


# The icon: red has four in a row diagonally, and those spaces light up as in the game.
ICON = [
    ". . . . . . .",
    ". . . . . . .",
    ". . . . R . .",
    ". . . R Y . .",
    ". . R Y Y . Y",
    ". R Y R Y R .",
]
ICON_LIT = {(1, 5), (2, 4), (3, 3), (4, 2)}


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """The web version's 64 x 64 icon, scaled to rect."""
    size = rect.width * SMOOTH
    big = pygame.Surface((size, size), pygame.SRCALPHA)
    big.fill((*theme.BOARD_LINE, 0))
    unit = size / 64
    for row, line in enumerate(ICON):
        for col, char in enumerate(line.split()):
            x = (4.5 + col * 8) * unit
            y = (8.5 + row * 8) * unit
            lit = (col, row) in ICON_LIT
            space = pygame.Rect(round(x), round(y), round(7 * unit), round(7 * unit))
            pygame.draw.rect(big, mix(theme.BOARD_LINE, theme.RED, 0.45) if lit else theme.BOARD_LINE, space, border_radius=round(1.6 * unit))
            center = (x + 3.5 * unit, y + 3.5 * unit)
            if char == "R":
                if lit:
                    pygame.draw.circle(big, theme.WHITE, center, 3.25 * unit)
                pygame.draw.circle(big, theme.RED, center, (2.55 if lit else 2.9) * unit)
            elif char == "Y":
                tile = pygame.Rect(round(x + 0.85 * unit), round(y + 0.85 * unit), round(5.3 * unit), round(5.3 * unit))
                pygame.draw.rect(big, theme.YELLOW, tile, border_radius=round(1.2 * unit))
    surface.blit(pygame.transform.smoothscale(big, rect.size), rect.topleft)
