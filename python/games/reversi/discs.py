"""The discs and the icon, drawn smoothly. Yellow plays round discs and purple
plays rings, so the two differ in shape, not only in color."""

from __future__ import annotations

import functools

import pygame

from games.shared import theme
from games.shared.theme import mix

#: Shapes are drawn this many times bigger, then scaled down, for smooth edges.
SMOOTH = 4


def draw_disc_shape(surface: pygame.Surface, player: str, center, unit: float, kind: str = "disc") -> None:
    """Draws player's disc around center, laid out as the web version's 24 x 24
    picture with unit pixels to each of its units. kind is "disc" for a disc on
    the board, or "mark" for the small one on a disc that a move would flip."""
    if player == "yellow":
        if kind == "mark":
            # A dark rim around it, so it stands out on a disc of the same color.
            pygame.draw.circle(surface, theme.BOARD, center, 11.25 * unit)
            pygame.draw.circle(surface, theme.YELLOW, center, 10 * unit)
        else:
            pygame.draw.circle(surface, theme.YELLOW_INK, center, 10.375 * unit)
            pygame.draw.circle(surface, theme.YELLOW, center, 9.625 * unit)
    else:
        width = (6 if kind == "mark" else 5) * unit
        pygame.draw.circle(surface, theme.PURPLE, center, 7.5 * unit + width / 2, width=max(1, round(width)))


@functools.lru_cache(maxsize=128)
def disc_image(player: str, size: int, kind: str = "disc") -> pygame.Surface:
    """player's disc on a see-through square of size pixels."""
    big = pygame.Surface((size * SMOOTH, size * SMOOTH), pygame.SRCALPHA)
    big.fill((0, 0, 0, 0))
    draw_disc_shape(big, player, (size * SMOOTH / 2, size * SMOOTH / 2), size * SMOOTH / 24, kind)
    return pygame.transform.smoothscale(big, (size, size))


def blit_disc(
    surface: pygame.Surface,
    player: str,
    center,
    size: float,
    kind: str = "disc",
    alpha: float = 1.0,
    scale_x: float = 1.0,
) -> None:
    """Draws player's disc in a square of size pixels around center, alpha of
    the way opaque, and squeezed to scale_x of its width while it flips."""
    size = round(size)
    if size < 2 or alpha <= 0 or scale_x <= 0:
        return
    image = disc_image(player, size, kind)
    if scale_x < 1:
        image = pygame.transform.smoothscale(image, (max(1, round(size * scale_x)), size))
    elif alpha < 1:
        image = image.copy()
    if alpha < 1:
        image.set_alpha(round(255 * alpha))
    surface.blit(image, image.get_rect(center=(round(center[0]), round(center[1]))))


@functools.lru_cache(maxsize=16)
def badge_image(player: str, size: int, radius: int, disc: int) -> pygame.Surface:
    """player's disc, disc pixels wide, on a dark square of size pixels with
    rounded corners: the one beside each name, and on the result panel."""
    big = pygame.Surface((size * SMOOTH, size * SMOOTH), pygame.SRCALPHA)
    big.fill((*theme.BOARD, 0))
    pygame.draw.rect(big, theme.BOARD, big.get_rect(), border_radius=radius * SMOOTH)
    draw_disc_shape(big, player, (size * SMOOTH / 2, size * SMOOTH / 2), disc * SMOOTH / 24)
    return pygame.transform.smoothscale(big, (size, size))


# The icon: a corner of a game, with solid yellow discs, purple rings, and a move to make.
ICON_SQUARES = [
    ["yellow", "purple", None],
    ["purple", "yellow", "yellow"],
    ["move", "purple", "yellow"],
]


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """The web version's 64 x 64 icon, scaled to rect."""
    size = rect.width * SMOOTH
    big = pygame.Surface((size, size), pygame.SRCALPHA)
    big.fill((*theme.BOARD_LINE, 0))
    unit = size / 64
    for y, row in enumerate(ICON_SQUARES):
        for x, content in enumerate(row):
            left = (8 + x * 16) * unit
            top = (8 + y * 16) * unit
            tile = pygame.Rect(round(left), round(top), round(15 * unit), round(15 * unit))
            pygame.draw.rect(big, theme.BOARD_LINE, tile, border_radius=round(3 * unit))
            center = (left + 7.5 * unit, top + 7.5 * unit)
            if content == "yellow":
                pygame.draw.circle(big, theme.YELLOW, center, 5.75 * unit)
            elif content == "purple":
                pygame.draw.circle(big, theme.PURPLE, center, (4.4 + 1.45) * unit, width=round(2.9 * unit))
            elif content == "move":
                pygame.draw.circle(big, mix(theme.BOARD_LINE, theme.YELLOW, 0.6), center, 2 * unit)
    surface.blit(pygame.transform.smoothscale(big, rect.size), rect.topleft)
