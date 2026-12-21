"""The snake's head, its body and the apple, drawn from the web version's SVG
pictures. Each is drawn four times as big and scaled down, for smooth edges,
and kept for the next frame."""

from __future__ import annotations

import functools
import re

import pygame

from games.shared import theme

SCALE = 4

#: A body part on every other cell is a little darker: 84% green, 16% ink.
BODY_DARK = tuple(round(a * 0.84 + b * 0.16) for a, b in zip(theme.GREEN, theme.GREEN_INK))

# The web version's pictures, in a 24 by 24 box.
HEAD_EYES_SHUT = "M12.6 5.1l4.8 4.8m0-4.8l-4.8 4.8M12.6 14.1l4.8 4.8m0-4.8l-4.8 4.8"
APPLE_STEM = "M12 8.5c0-2 .5-3.6 1.8-5"
APPLE_LEAF = "M13.4 5.6c.6-2.2 2.6-3.4 5.4-3.1-.6 2.3-2.6 3.5-5.4 3.1z"
APPLE = (
    "M12 8.2c1.6-1.3 4.2-1.6 6 0 2.4 2.2 1.7 7-.6 10-1.4 1.9-3.3 2.6-5.4 1.7"
    "-2.1.9-4 .2-5.4-1.7-2.3-3-3-7.8-.6-10 1.8-1.6 4.4-1.3 6 0z"
)

TOKEN = re.compile(r"[MmLlCcZz]|[-+]?(?:\d+\.?\d*|\.\d+)")


def svg_path(d: str, steps: int = 10) -> list[list[tuple[float, float]]]:
    """The parts of an SVG path made of M, L, C and Z commands, as lists of points."""
    tokens = TOKEN.findall(d)
    parts: list[list[tuple[float, float]]] = []
    points: list[tuple[float, float]] = []
    x = y = 0.0
    command = ""
    index = 0
    while index < len(tokens):
        if tokens[index].isalpha():
            command = tokens[index]
            index += 1
            if command in "Zz":
                if points:
                    x, y = points[0]
                continue
        kind = command.upper()
        count = 6 if kind == "C" else 2
        values = [float(token) for token in tokens[index:index + count]]
        index += count
        ox, oy = (x, y) if command.islower() else (0.0, 0.0)
        if kind == "M":
            if points:
                parts.append(points)
            x, y = ox + values[0], oy + values[1]
            points = [(x, y)]
            # More numbers after a move are lines.
            command = "l" if command == "m" else "L"
        elif kind == "L":
            x, y = ox + values[0], oy + values[1]
            points.append((x, y))
        else:
            x1, y1, x2, y2, x3, y3 = values
            x1, y1, x2, y2, x3, y3 = ox + x1, oy + y1, ox + x2, oy + y2, ox + x3, oy + y3
            for step in range(1, steps + 1):
                t = step / steps
                u = 1 - t
                points.append((
                    u * u * u * x + 3 * u * u * t * x1 + 3 * u * t * t * x2 + t * t * t * x3,
                    u * u * u * y + 3 * u * u * t * y1 + 3 * u * t * t * y2 + t * t * t * y3,
                ))
            x, y = x3, y3
    if points:
        parts.append(points)
    return parts


def _canvas(size: int) -> tuple[pygame.Surface, float]:
    """A clear surface to draw on, and how many pixels one of the 24 units is."""
    return pygame.Surface((size * SCALE, size * SCALE), pygame.SRCALPHA), size * SCALE / 24


def _done(canvas: pygame.Surface, size: int) -> pygame.Surface:
    return pygame.transform.smoothscale(canvas, (size, size))


def stroke(canvas: pygame.Surface, points, color, width: float, unit: float) -> None:
    """A line through points, width units wide, with round ends and joins."""
    scaled = [pygame.Vector2(px * unit, py * unit) for px, py in points]
    radius = width * unit / 2
    for start, end in zip(scaled, scaled[1:]):
        if start == end:
            continue
        # A band as wide as the line, square to it. (pygame.draw.line makes
        # slanted lines thinner.)
        side = (end - start).normalize().rotate(90) * radius
        pygame.draw.polygon(canvas, color, [start + side, end + side, end - side, start - side])
    for point in scaled:
        pygame.draw.circle(canvas, color, point, radius)


def _fill(canvas: pygame.Surface, d: str, color, unit: float) -> None:
    for points in svg_path(d):
        pygame.draw.polygon(canvas, color, [(px * unit, py * unit) for px, py in points])


@functools.cache
def head(size: int, angle: int, eyes_shut: bool) -> pygame.Surface:
    """The head, turned clockwise by angle degrees from facing right."""
    canvas, unit = _canvas(size)
    pygame.draw.rect(canvas, theme.GREEN, pygame.Rect(unit, unit, 22 * unit, 22 * unit), border_radius=round(9 * unit))
    if eyes_shut:
        for points in svg_path(HEAD_EYES_SHUT):
            stroke(canvas, points, theme.BOARD, 2, unit)
    else:
        for y in (7.5, 16.5):
            pygame.draw.circle(canvas, theme.WHITE, (15 * unit, y * unit), 3.3 * unit)
            pygame.draw.circle(canvas, theme.BOARD, (16.3 * unit, y * unit), 1.7 * unit)
    return pygame.transform.rotate(_done(canvas, size), -angle)


@functools.cache
def body(size: int, dark: bool, scale: float) -> pygame.Surface:
    """A part of the body, shrunk by scale toward the tip of the tail."""
    canvas = pygame.Surface((size * SCALE, size * SCALE), pygame.SRCALPHA)
    side = size * SCALE * scale
    face = pygame.Rect(0, 0, round(side), round(side))
    face.center = (size * SCALE // 2, size * SCALE // 2)
    pygame.draw.rect(canvas, BODY_DARK if dark else theme.GREEN, face, border_radius=round(side * 0.3))
    return _done(canvas, size)


@functools.cache
def apple(size: int) -> pygame.Surface:
    canvas, unit = _canvas(size)
    for points in svg_path(APPLE_STEM):
        stroke(canvas, points, theme.YELLOW_INK, 1.6, unit)
    _fill(canvas, APPLE_LEAF, theme.GREEN, unit)
    _fill(canvas, APPLE, theme.RED, unit)
    shine = pygame.Surface(canvas.get_size(), pygame.SRCALPHA)
    pygame.draw.ellipse(shine, (255, 255, 255, 115), pygame.Rect((8.6 - 1.4) * unit, (11.6 - 2.3) * unit, 2.8 * unit, 4.6 * unit))
    canvas.blit(shine, (0, 0))
    return _done(canvas, size)
