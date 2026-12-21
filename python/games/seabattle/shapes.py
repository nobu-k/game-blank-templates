"""Ships, shots and cursors, drawn smoothly: each is drawn SMOOTH times bigger
and scaled down, and kept for the next frame. Sizes are in the web version's
units, 10 to a square of the grid."""

from __future__ import annotations

import functools
import math

import pygame

from games.shared import theme, ui
from games.shared.theme import mix

SMOOTH = 4

LABEL = (127, 151, 170)
SPLASH = (169, 188, 203)
#: The web version's --white, a little softer than pure white.
HULL = (242, 245, 247)
#: Over the enemy's grid until the battle starts.
SHADE = (22, 36, 47, 184)

#: How each look of a ship is drawn: fill, edge, edge width, dashes (on, off), turret color.
LOOKS = {
    "afloat": (HULL, None, 0.0, None, LABEL),
    "sunk": (theme.RED_INK, theme.RED, 0.6, None, None),
    "revealed": (None, HULL, 0.7, (2.0, 1.2), LABEL),
    "ghost": ((*theme.GREEN, round(255 * 0.85)), None, 0.0, None, theme.GREEN_INK),
    "blocked": ((*theme.RED, round(255 * 0.22)), theme.RED, 0.8, (1.6, 1.2), None),
}


def quad(start, control, end, steps: int = 8):
    """Points along a quadratic curve, without its start."""
    points = []
    for index in range(1, steps + 1):
        t = index / steps
        a, b, c = (1 - t) ** 2, 2 * (1 - t) * t, t * t
        points.append((a * start[0] + b * control[0] + c * end[0], a * start[1] + b * control[1] + c * end[1]))
    return points


def hull_outline(left: float, top: float, right: float, bottom: float) -> list[tuple[float, float]]:
    """The outline of a ship over the squares from (left, top) up to but not
    including (right, bottom), in units: its bow at the right or bottom end."""
    across = right - left >= bottom - top
    u0, u1 = (left, right) if across else (top, bottom)
    v0, v1 = (top, bottom) if across else (left, right)
    a = u0 * 10 + 1.2
    b = u1 * 10 - 1.2
    mid = (v0 + v1) / 2 * 10
    half = (v1 - v0) * 10 * 0.34

    def point(u, v):
        return (u, v) if across else (v, u)

    points = [point(a + 1.8, mid - half), point(b - 4.5, mid - half)]
    points += quad(point(b - 4.5, mid - half), point(b - 1.2, mid - half), point(b, mid))
    points += quad(point(b, mid), point(b - 1.2, mid + half), point(b - 4.5, mid + half))
    points.append(point(a + 1.8, mid + half))
    points += quad(point(a + 1.8, mid + half), point(a, mid + half), point(a, mid + half - 1.8), 4)
    points.append(point(a, mid - half + 1.8))
    points += quad(point(a, mid - half + 1.8), point(a, mid - half), point(a + 1.8, mid - half), 4)
    return points[:-1]


def stroke(surface: pygame.Surface, color, points, width: float, closed: bool = True, round_caps: bool = False) -> None:
    """A line through points, width pixels wide, with round joints."""
    if len(points) < 2 or width <= 0:
        return
    path = [*points, points[0]] if closed else list(points)
    for start, end in zip(path, path[1:]):
        pygame.draw.line(surface, color, start, end, max(1, round(width)))
    joints = path if closed or round_caps else path[1:-1]
    for x, y in joints:
        pygame.draw.circle(surface, color, (x, y), width / 2)


def dashed(surface: pygame.Surface, color, points, width: float, on: float, off: float) -> None:
    """A closed dashed line through points: on pixels drawn, off pixels left out."""
    path = [*points, points[0]]
    drawing, left, current = True, on, [path[0]]
    for start, end in zip(path, path[1:]):
        length = math.dist(start, end)
        done = 0.0
        while length - done > left:
            done += left
            t = done / length
            point = (start[0] + (end[0] - start[0]) * t, start[1] + (end[1] - start[1]) * t)
            if drawing:
                stroke(surface, color, [*current, point], width, closed=False)
            drawing = not drawing
            left = on if drawing else off
            current = [point]
        left -= length - done
        current.append(end)
    if drawing:
        stroke(surface, color, current, width, closed=False)


@functools.lru_cache(maxsize=256)
def hull_image(columns: int, rows: int, look: str, unit: float) -> pygame.Surface:
    """A ship over a box of columns x rows squares, with a margin of one unit
    all around for its edge."""
    fill, edge, edge_width, dashes, _ = LOOKS[look]

    def draw(big, scale):
        k = unit * scale
        points = [((x + 1) * k, (y + 1) * k) for x, y in hull_outline(0, 0, columns, rows)]
        if fill:
            pygame.draw.polygon(big, fill, points)
        if edge:
            if dashes:
                dashed(big, edge, points, edge_width * k, dashes[0] * k, dashes[1] * k)
            else:
                stroke(big, edge, points, edge_width * k)

    size = (round((columns * 10 + 2) * unit), round((rows * 10 + 2) * unit))
    return ui.smooth(size, draw, SMOOTH, edge or fill)


@functools.lru_cache(maxsize=64)
def dot_image(color, radius: float) -> pygame.Surface:
    size = math.ceil(radius * 2) + 2
    return ui.smooth((size, size), lambda big, scale: pygame.draw.circle(big, color, (size * scale / 2,) * 2, radius * scale), SMOOTH, color)


def cross(big, color, center, size: float, width: float) -> None:
    x, y = center
    stroke(big, color, [(x - size, y - size), (x + size, y + size)], width, closed=False, round_caps=True)
    stroke(big, color, [(x - size, y + size), (x + size, y - size)], width, closed=False, round_caps=True)


@functools.lru_cache(maxsize=64)
def mark_image(kind: str, unit: float) -> pygame.Surface:
    """What fills a square of the grid, 10 units wide: a shot that missed,
    hit or sank, the last shot's frame, or a cursor."""

    def draw(big, scale):
        k = unit * scale
        middle = (5 * k, 5 * k)
        square = pygame.Rect(0, 0, 0, 0)
        if kind == "miss":
            pygame.draw.circle(big, SPLASH, middle, (1.9 + 0.55) * k, max(1, round(1.1 * k)))
        elif kind == "hit":
            pygame.draw.circle(big, theme.RED, middle, 3.4 * k)
            cross(big, theme.RED_INK, middle, 1.55 * k, 1.2 * k)
        elif kind == "sunk":
            cross(big, HULL, middle, 2.1 * k, 1.1 * k)
        elif kind == "aim":
            pygame.draw.circle(big, theme.YELLOW, middle, (3.1 + 0.45) * k, max(1, round(0.9 * k)))
            for start, end in [((5, 0.8), (5, 3.2)), ((5, 6.8), (5, 9.2)), ((0.8, 5), (3.2, 5)), ((6.8, 5), (9.2, 5))]:
                stroke(big, theme.YELLOW, [(start[0] * k, start[1] * k), (end[0] * k, end[1] * k)], 0.9 * k, closed=False, round_caps=True)
        else:
            # A frame around the square: the last shot, the anchor of a ship
            # you place, or a square you fired at before.
            color, width = {"last": (theme.YELLOW, 0.8), "anchor": (theme.WHITE, 0.8), "taken": (LABEL, 0.7)}[kind]
            square = pygame.Rect(round((0.5 - width / 2) * k), round((0.5 - width / 2) * k), round((9 + width) * k), round((9 + width) * k))
            if kind == "taken":
                corners = rounded_corners(0.5 * k, 0.5 * k, 9 * k, 9 * k, 1.6 * k)
                dashed(big, color, corners, width * k, 1.5 * k, 1.0 * k)
            else:
                pygame.draw.rect(big, color, square, max(1, round(width * k)), border_radius=round((1.6 + width / 2) * k))

    size = round(10 * unit)
    return ui.smooth((size, size), draw, SMOOTH, theme.YELLOW if kind in ("aim", "last") else SPLASH)


def rounded_corners(x: float, y: float, width: float, height: float, radius: float) -> list[tuple[float, float]]:
    """The outline of a rounded rectangle as points."""
    points = []
    for cx, cy, start in [(x + width - radius, y + radius, -90), (x + width - radius, y + height - radius, 0), (x + radius, y + height - radius, 90), (x + radius, y + radius, 180)]:
        for step in range(7):
            angle = math.radians(start + step * 15)
            points.append((cx + math.cos(angle) * radius, cy + math.sin(angle) * radius))
    return points


@functools.lru_cache(maxsize=8)
def water_image(cell: int, margin: int) -> pygame.Surface:
    """The squares of the grid, without the labels."""
    from games.seabattle.model import SIZE

    unit = cell / 10

    def draw(big, scale):
        k = unit * scale
        for row in range(SIZE):
            for col in range(SIZE):
                square = pygame.Rect(round((margin / unit + col * 10 + 0.5) * k), round((margin / unit + row * 10 + 0.5) * k), round(9 * k), round(9 * k))
                pygame.draw.rect(big, theme.BOARD_LINE, square, border_radius=round(1.6 * k))

    size = margin + SIZE * cell
    return ui.smooth((size, size), draw, SMOOTH, theme.BOARD_LINE)


#: How a ship in the list beside a grid looks: fill, edge, edge width, dashes.
ROSTER_LOOKS = {
    "placed": (theme.TEXT, theme.TEXT, 1.4, None),
    "afloat": (theme.TEXT, theme.TEXT, 1.4, None),
    "waiting": (None, theme.MUTED, 1.4, None),
    "next": (None, theme.ACCENT, 2.0, (3.0, 2.0)),
    "sunk": (mix(theme.PAGE, theme.RED, 0.55), mix(theme.PAGE, theme.RED, 0.55), 1.4, None),
}


@functools.lru_cache(maxsize=32)
def roster_image(length: int, status: str, height: int) -> pygame.Surface:
    """A ship of the list beside a grid: as long as it is, height pixels tall."""
    fill, edge, edge_width, dashes = ROSTER_LOOKS[status]
    unit = height / 10

    def draw(big, scale):
        k = unit * scale
        points = [((x + 1) * k, (y + 1) * k) for x, y in hull_outline(0, 0, length, 1)]
        if fill:
            pygame.draw.polygon(big, fill, points)
        if dashes:
            dashed(big, edge, points, edge_width * k, dashes[0] * k, dashes[1] * k)
        else:
            stroke(big, edge, points, edge_width * k)
        if status == "sunk":
            stroke(big, theme.TEXT, [(4 * k, 9.5 * k), ((length * 10 - 2) * k, 2.5 * k)], 1.6 * k, closed=False, round_caps=True)

    return ui.smooth((round((length * 10 + 2) * unit), round(12 * unit)), draw, SMOOTH, edge)


def blit_scaled(surface: pygame.Surface, image: pygame.Surface, center, scale: float = 1.0, opacity: float = 1.0) -> None:
    """Draws image centered on center, scale times its size and see-through
    as much as opacity says."""
    if opacity <= 0 or scale <= 0:
        return
    if scale != 1.0:
        size = (max(1, round(image.get_width() * scale)), max(1, round(image.get_height() * scale)))
        image = pygame.transform.smoothscale(image, size)
    elif opacity < 1:
        image = image.copy()
    if opacity < 1:
        image.set_alpha(round(255 * opacity))
    surface.blit(image, image.get_rect(center=(round(center[0]), round(center[1]))))
