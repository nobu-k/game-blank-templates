"""The marks and the icon, drawn smoothly: X is a cross and O a ring, so they
differ in shape, not only in color."""

from __future__ import annotations

import functools
import math

import pygame

from games.shared import theme

#: Shapes are drawn this many times bigger, then scaled down, for smooth edges.
SMOOTH = 4


def thick_line(surface: pygame.Surface, color, start, end, width: float) -> None:
    """A line with round ends."""
    (x1, y1), (x2, y2) = start, end
    length = math.hypot(x2 - x1, y2 - y1)
    radius = width / 2
    if length > 0:
        nx, ny = -(y2 - y1) / length * radius, (x2 - x1) / length * radius
        pygame.draw.polygon(surface, color, [(x1 + nx, y1 + ny), (x2 + nx, y2 + ny), (x2 - nx, y2 - ny), (x1 - nx, y1 - ny)])
    pygame.draw.circle(surface, color, start, radius)
    pygame.draw.circle(surface, color, end, radius)


def ring(surface: pygame.Surface, color, center, radius: float, width: float, amount: float = 1.0) -> None:
    """A ring, or the first part of one: it starts at the top and goes clockwise."""
    if amount >= 1:
        pygame.draw.circle(surface, color, center, radius + width / 2, width=max(1, round(width)))
        return
    cx, cy = center
    steps = max(2, int(72 * amount))
    angles = [-math.pi / 2 + 2 * math.pi * amount * index / steps for index in range(steps + 1)]
    outer = [(cx + math.cos(a) * (radius + width / 2), cy + math.sin(a) * (radius + width / 2)) for a in angles]
    inner = [(cx + math.cos(a) * (radius - width / 2), cy + math.sin(a) * (radius - width / 2)) for a in reversed(angles)]
    pygame.draw.polygon(surface, color, outer + inner)
    for a in (angles[0], angles[-1]):
        pygame.draw.circle(surface, color, (cx + math.cos(a) * radius, cy + math.sin(a) * radius), width / 2)


def draw_mark_shape(surface: pygame.Surface, mark: str, color, box: pygame.Rect | tuple, progress=(1.0, 1.0), stroke: float = 2.5) -> None:
    """Draws mark in box, a square laid out as the web version's 24 x 24 picture.
    progress says how much of each stroke is drawn, from 0 to 1."""
    x, y, size = box[0], box[1], box[2]
    unit = size / 24
    width = stroke * unit
    if mark == "X":
        for (x1, y1, x2, y2), amount in zip([(6, 6, 18, 18), (18, 6, 6, 18)], progress):
            if amount > 0:
                start = (x + x1 * unit, y + y1 * unit)
                end = (x + (x1 + (x2 - x1) * min(amount, 1)) * unit, y + (y1 + (y2 - y1) * min(amount, 1)) * unit)
                thick_line(surface, color, start, end, width)
    elif progress[0] > 0:
        ring(surface, color, (x + 12 * unit, y + 12 * unit), 6.75 * unit, width, progress[0])


def mark_image(mark: str, size: int, color, progress=(1.0, 1.0)) -> pygame.Surface:
    """A mark on a see-through square of size pixels."""
    if progress == (1.0, 1.0):
        return _finished_mark(mark, size, tuple(color))
    return _render(mark, size, tuple(color), progress)


@functools.lru_cache(maxsize=64)
def _finished_mark(mark: str, size: int, color) -> pygame.Surface:
    return _render(mark, size, color, (1.0, 1.0))


def _render(mark: str, size: int, color, progress) -> pygame.Surface:
    big = pygame.Surface((size * SMOOTH, size * SMOOTH), pygame.SRCALPHA)
    big.fill((*color, 0))
    draw_mark_shape(big, mark, color, (0, 0, size * SMOOTH), progress)
    return pygame.transform.smoothscale(big, (size, size))


# The icon: X has three in a row diagonally, and those squares light up as in the game.
ICON_MARKS = ["X", "O", None, None, "X", None, "O", None, "X"]
ICON_LIT = (0, 4, 8)


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """The web version's 64 x 64 icon, scaled to rect."""
    size = rect.width * SMOOTH
    big = pygame.Surface((size, size), pygame.SRCALPHA)
    big.fill((*theme.BOARD_LINE, 0))
    unit = size / 64
    for square, mark in enumerate(ICON_MARKS):
        x = (8 + square % 3 * 16) * unit
        y = (8 + square // 3 * 16) * unit
        lit = square in ICON_LIT
        tile = pygame.Rect(round(x), round(y), round(15 * unit), round(15 * unit))
        pygame.draw.rect(big, theme.RED if lit else theme.BOARD_LINE, tile, border_radius=round(3.5 * unit))
        color = (theme.RED_INK if lit else theme.RED) if mark == "X" else (theme.BLUE_INK if lit else theme.BLUE)
        if mark == "X":
            thick_line(big, color, (x + 4.5 * unit, y + 4.5 * unit), (x + 10.5 * unit, y + 10.5 * unit), 2.25 * unit)
            thick_line(big, color, (x + 10.5 * unit, y + 4.5 * unit), (x + 4.5 * unit, y + 10.5 * unit), 2.25 * unit)
        elif mark == "O":
            ring(big, color, (x + 7.5 * unit, y + 7.5 * unit), 3.6 * unit, 2.25 * unit)
    surface.blit(pygame.transform.smoothscale(big, rect.size), rect.topleft)
