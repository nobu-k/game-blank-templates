"""The players' symbols and badges, and the icon in the list of games. Green's
symbol is a circle and purple's a diamond: color is never the only cue."""

from __future__ import annotations

import functools

import pygame

from games.shared import theme

#: Shapes are drawn this many times bigger, then scaled down, for smooth edges.
SMOOTH = 4

COLORS = {"green": (theme.GREEN, theme.GREEN_INK), "purple": (theme.PURPLE, theme.PURPLE_INK)}

#: The pale stones, the web version's --white.
PALE = (242, 245, 247)


def draw_symbol(surface: pygame.Surface, player: str, color, center, size: float) -> None:
    """player's symbol, size wide, as the web version's 24 x 24 picture: a
    circle 14 across for green, a diamond 17.6 across for purple."""
    cx, cy = center
    unit = size / 24
    if player == "green":
        pygame.draw.circle(surface, color, (cx, cy), 7 * unit)
    else:
        d = 8.8 * unit
        pygame.draw.polygon(surface, color, [(cx, cy - d), (cx + d, cy), (cx, cy + d), (cx - d, cy)])


@functools.lru_cache(maxsize=32)
def badge_image(player: str, size: int) -> pygame.Surface:
    """player's symbol on a square in their color, size pixels wide."""
    big = pygame.Surface((size * SMOOTH, size * SMOOTH), pygame.SRCALPHA)
    fill, ink = COLORS.get(player, COLORS["green"])
    big.fill((*fill, 0))
    pygame.draw.rect(big, fill, big.get_rect(), border_radius=round(5 / 24 * size * SMOOTH))
    draw_symbol(big, player, ink, big.get_rect().center, size * SMOOTH * 0.65)
    return pygame.transform.smoothscale(big, (size, size))


def blit_badge(surface: pygame.Surface, player: str, center, size: int) -> None:
    image = badge_image(player, size)
    surface.blit(image, image.get_rect(center=(round(center[0]), round(center[1]))))


def badge_icon(player: str):
    """A badge for a stat in the header: ui.Stat's icon."""

    def draw(surface: pygame.Surface, center, size: int) -> None:
        blit_badge(surface, player, center, size)

    return draw


# The icon: a small board with a store at each end, two rows of three pits,
# and stones. Each pit as (x, y, stones), and where the stones sit in a pit.
ICON_PITS = [(23, 23, 2), (32, 23, 0), (41, 23, 3), (23, 41, 1), (32, 41, 4), (41, 41, 2)]
ICON_SPOTS = [(-1.6, -1.2), (1.7, 0.4), (-0.9, 2), (0.6, -2.4)]


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """The web version's 64 x 64 icon, scaled to rect."""
    size = rect.width * SMOOTH
    big = pygame.Surface((size, size), pygame.SRCALPHA)
    big.fill((*theme.BOARD, 0))
    unit = size / 64

    def box(x, y, width, height):
        return pygame.Rect(round(x * unit), round(y * unit), round(width * unit), round(height * unit))

    hole = theme.mix(theme.BOARD_LINE, (0, 0, 0), 0.35)
    pygame.draw.rect(big, theme.BOARD_LINE, box(5, 15, 54, 34), border_radius=round(9 * unit))
    for x, color in ((8, theme.PURPLE), (48, theme.GREEN)):
        pygame.draw.rect(big, color, box(x - 0.75, 17.25, 9.5, 29.5), border_radius=round(4.75 * unit))
        pygame.draw.rect(big, hole, box(x + 0.75, 18.75, 6.5, 26.5), border_radius=round(3.25 * unit))
    for stone in range(5):
        pygame.draw.circle(big, PALE, ((52 + (1.3 if stone % 2 else -1.3)) * unit, (38 - stone * 3) * unit), 1.7 * unit)
    for y in (34, 30):
        pygame.draw.circle(big, PALE, (12 * unit, y * unit), 1.7 * unit)
    for x, y, stones in ICON_PITS:
        pygame.draw.circle(big, hole, (x * unit, y * unit), 4.6 * unit)
        for dx, dy in ICON_SPOTS[:stones]:
            pygame.draw.circle(big, PALE, ((x + dx) * unit, (y + dy) * unit), 1.5 * unit)
    surface.blit(pygame.transform.smoothscale(big, rect.size), rect.topleft)
