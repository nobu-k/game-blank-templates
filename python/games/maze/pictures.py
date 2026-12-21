"""The pieces of the maze as pictures: the marker, the digger, the flag, the
arrows into new squares and the dots of the way. Each is drawn with smooth
edges once for a square size and kept."""

from __future__ import annotations

import functools
import math

import pygame

from games.shared import theme, ui

WALL = (219, 229, 235)
#: Squares not carved yet.
ROCK = (47, 71, 89)
TRAIL = theme.mix(theme.BOARD, theme.BLUE, 0.3)
#: The way the digger can go back.
DIG = theme.mix(theme.BOARD, theme.RED, 0.55)
SHINE = theme.mix(theme.YELLOW, theme.WHITE, 0.6)
OPENING = theme.mix(theme.BOARD, theme.YELLOW, 0.85)

#: Where each arrow of an opening points, as a turn from pointing right (counterclockwise, as pygame turns).
TURNS = {"up": 90, "right": 0, "down": -90, "left": 180}


def wall_width(squares: int) -> float:
    """How thick the walls are, in squares: thinner on bigger squares."""
    return min(0.13, 0.04 + squares * 0.0045)


def _size(unit: float) -> int:
    return max(2, math.ceil(unit))


@functools.lru_cache(maxsize=16)
def marker(unit: float) -> pygame.Surface:
    """You: a yellow ball with a shine, one square big, centered."""
    size = _size(unit)

    def draw(big: pygame.Surface, scale: int) -> None:
        center = (size * scale / 2, size * scale / 2)
        pygame.draw.circle(big, theme.YELLOW_INK, center, (0.3 + 0.025) * unit * scale)
        pygame.draw.circle(big, theme.YELLOW, center, (0.3 - 0.025) * unit * scale)
        shine = (center[0] - 0.09 * unit * scale, center[1] - 0.09 * unit * scale)
        pygame.draw.circle(big, SHINE, shine, 0.08 * unit * scale)

    return ui.smooth((size, size), draw, background=theme.BOARD)


@functools.lru_cache(maxsize=16)
def digger(unit: float) -> pygame.Surface:
    """The digger of a new maze: a red diamond, one square big, centered."""
    size = _size(unit)

    def draw(big: pygame.Surface, scale: int) -> None:
        middle = size * scale / 2
        for reach, color in [(0.2 * math.sqrt(2) + 0.035, theme.RED_INK), (0.2 * math.sqrt(2) - 0.035, theme.RED)]:
            r = reach * unit * scale
            pygame.draw.polygon(big, color, [(middle, middle - r), (middle + r, middle), (middle, middle + r), (middle - r, middle)])

    return ui.smooth((size, size), draw, background=theme.BOARD)


@functools.lru_cache(maxsize=16)
def exit_flag(unit: float) -> pygame.Surface:
    """The exit: a green square with a flag, one square big."""
    size = _size(unit)

    def draw(big: pygame.Surface, scale: int) -> None:
        k = unit * scale
        pygame.draw.rect(big, theme.GREEN, pygame.Rect(round(0.14 * k), round(0.14 * k), round(0.72 * k), round(0.72 * k)), border_radius=round(0.14 * k))
        pygame.draw.rect(big, theme.GREEN_INK, pygame.Rect(round(0.36 * k), round(0.27 * k), round(0.07 * k), round(0.48 * k)))
        pygame.draw.polygon(big, theme.GREEN_INK, [(0.43 * k, 0.27 * k), (0.72 * k, 0.39 * k), (0.43 * k, 0.51 * k)])

    return ui.smooth((size, size), draw, background=theme.BOARD)


@functools.lru_cache(maxsize=16)
def opening(unit: float, direction: str) -> pygame.Surface:
    """A small arrow pointing into a square you haven't been to, half a square big, centered."""
    size = _size(unit / 2)

    def draw(big: pygame.Surface, scale: int) -> None:
        k = unit * scale
        middle = size * scale / 2
        points = [(middle - 0.07 * k, middle - 0.11 * k), (middle + 0.05 * k, middle), (middle - 0.07 * k, middle + 0.11 * k)]
        width = 0.06 * k
        for start, end in zip(points, points[1:]):
            pygame.draw.line(big, OPENING, start, end, max(1, round(width)))
        for point in points:
            pygame.draw.circle(big, OPENING, point, width / 2)

    return pygame.transform.rotate(ui.smooth((size, size), draw, background=theme.BOARD), TURNS[direction])


@functools.lru_cache(maxsize=16)
def way_dot(unit: float) -> pygame.Surface:
    """One dot of the way to the exit."""
    size = _size(0.2 * unit)

    def draw(big: pygame.Surface, scale: int) -> None:
        pygame.draw.circle(big, theme.PURPLE, (size * scale / 2, size * scale / 2), 0.08 * unit * scale)

    return ui.smooth((size, size), draw, background=theme.BOARD)


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """A small maze, four squares wide, with the trail so far, you and the flag."""

    def draw(big: pygame.Surface, scale: int) -> None:
        k = rect.width / 64 * scale
        for col, row in [(0, 0), (1, 0), (1, 1)]:
            pygame.draw.rect(big, theme.mix(theme.BOARD, theme.BLUE, 0.35), pygame.Rect(round((8 + col * 12) * k), round((8 + row * 12) * k), round(12 * k), round(12 * k)))
        pygame.draw.rect(big, theme.GREEN, pygame.Rect(round(46 * k), round(46 * k), round(8 * k), round(8 * k)), border_radius=round(1.6 * k))
        pygame.draw.rect(big, theme.GREEN_INK, pygame.Rect(round(48.4 * k), round(47.6 * k), round(1 * k), round(5 * k)))
        pygame.draw.polygon(big, theme.GREEN_INK, [(49.4 * k, 47.6 * k), (52.6 * k, 48.9 * k), (49.4 * k, 50.2 * k)])
        walls = [
            ((8, 8), (56, 8)), ((8, 20), (20, 20)), ((20, 32), (32, 32)), ((32, 44), (44, 44)), ((8, 56), (56, 56)),
            ((8, 8), (8, 56)), ((20, 32), (20, 44)), ((32, 8), (32, 32)), ((32, 44), (32, 56)), ((44, 20), (44, 44)), ((56, 8), (56, 56)),
        ]
        for start, end in walls:
            line(big, WALL, (start[0] * k, start[1] * k), (end[0] * k, end[1] * k), 2.6 * k)
        pygame.draw.circle(big, theme.YELLOW_INK, (26 * k, 26 * k), 4.0 * k)
        pygame.draw.circle(big, theme.YELLOW, (26 * k, 26 * k), 3.2 * k)

    surface.blit(ui.smooth(rect.size, draw, background=theme.BOARD), rect)


def line(surface: pygame.Surface, color, start, end, width: float) -> None:
    """A straight line across or down, with round ends."""
    x0, x1 = sorted((start[0], end[0]))
    y0, y1 = sorted((start[1], end[1]))
    half = width / 2
    # Rounding the edges rather than the size keeps lines that meet in line with each other.
    left, top = round(x0 - half), round(y0 - half)
    right, bottom = max(left + 1, round(x1 + half)), max(top + 1, round(y1 + half))
    pygame.draw.rect(surface, color, pygame.Rect(left, top, right - left, bottom - top), border_radius=max(0, round(half)))
