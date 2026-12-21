"""Pictures of dice: a die with its pips, the small outlined dice on the score
sheet, and the game's icon. Shapes are drawn big and scaled down, so their
edges come out smooth."""

from __future__ import annotations

import functools
import math

import pygame

from games.shared import theme, ui

#: Where the pips go on each face, in a 100 × 100 box.
PIPS = {
    1: [(50, 50)],
    2: [(27, 27), (73, 73)],
    3: [(27, 27), (50, 50), (73, 73)],
    4: [(27, 27), (73, 27), (27, 73), (73, 73)],
    5: [(27, 27), (73, 27), (50, 50), (27, 73), (73, 73)],
    6: [(27, 25), (73, 25), (27, 50), (73, 50), (27, 75), (73, 75)],
}

DIE = (247, 249, 250)
PIP = (22, 36, 47)
#: A die before the first roll of a turn, still in the cup: faint on the table.
WAITING = theme.mix(theme.BOARD, DIE, 0.18)


def face_key(face) -> int | str:
    """A face from 1 to 6 as it is, and anything else (which only a step in
    progress can give) as text, so that a mistake is easy to spot."""
    if isinstance(face, int) and not isinstance(face, bool) and face in PIPS:
        return face
    return str(face)


def margin(size: int) -> int:
    """The room around a die's picture for its shadow and its outline."""
    return max(4, round(size * 0.08))


@functools.lru_cache(maxsize=256)
def die_image(size: int, face: int | str, fill: tuple, outline: float, pips: bool) -> pygame.Surface:
    """A die size pixels across, with margin(size) more on every side for its
    shadow: fill is its color, outline how strongly the white outline shows
    (0 to 1), and pips whether they show yet. A face that isn't 1 to 6 shows as
    red text. It goes on the dark table, whose color it uses at its edges."""
    room = margin(size)
    full = size + room * 2
    # The shadow: the die's shape, blurred and a little lower.
    image = pygame.Surface((full, full), pygame.SRCALPHA)
    shade = pygame.Rect(0, 0, round(size * 0.94), round(size * 0.94))
    shade.center = (full // 2, full // 2 + 2)
    pygame.draw.rect(image, (0, 0, 0, 102), shade, border_radius=round(size * 0.19))
    image = pygame.transform.gaussian_blur(image, 3)

    def draw(big: pygame.Surface, scale: int) -> None:
        unit = size * scale / 100
        left = room * scale
        body = pygame.Rect(round(left + 3 * unit), round(left + 3 * unit), round(94 * unit), round(94 * unit))
        radius = 19 * unit
        if outline > 0:
            # A white line 6 wide along the edge, half outside and half inside.
            width = 6 * unit
            pygame.draw.rect(big, theme.mix(theme.BOARD, theme.WHITE, outline), body.inflate(round(width), round(width)), border_radius=round(radius + width / 2))
            pygame.draw.rect(big, theme.mix(fill, theme.WHITE, outline), body, border_radius=round(radius))
            body = body.inflate(-round(width), -round(width))
            radius -= width / 2
        pygame.draw.rect(big, fill, body, border_radius=round(radius))
        if pips and isinstance(face, int):
            for x, y in PIPS[face]:
                pygame.draw.circle(big, PIP, (left + x * unit, left + y * unit), 9.5 * unit)

    picture = ui.smooth((full, full), draw, background=theme.BOARD, solid=True)
    image.blit(picture, (0, 0))
    if pips and isinstance(face, str):
        ui.text(image, face, max(8, round(size * 0.4)), theme.RED_INK, (full // 2, full // 2), "center", bold=True)
    return image


@functools.lru_cache(maxsize=16)
def waiting_image(size: int) -> pygame.Surface:
    """A die that hasn't been rolled yet this turn, the size of die_image."""
    room = margin(size)
    full = size + room * 2

    def draw(big: pygame.Surface, scale: int) -> None:
        unit = size * scale / 100
        left = room * scale
        body = pygame.Rect(round(left + 3 * unit), round(left + 3 * unit), round(94 * unit), round(94 * unit))
        pygame.draw.rect(big, WAITING, body, border_radius=round(19 * unit))

    return ui.smooth((full, full), draw, background=theme.BOARD)


@functools.lru_cache(maxsize=32)
def mini_die(size: int, face: int, color: tuple, background: tuple) -> pygame.Surface:
    """The small outlined die in front of Ones to Sixes on the sheet, with a
    pixel more on every side for its outline."""
    pad = 1

    def draw(big: pygame.Surface, scale: int) -> None:
        unit = size * scale / 100
        left = pad * scale
        width = 8 * unit
        body = pygame.Rect(round(left + 3 * unit), round(left + 3 * unit), round(94 * unit), round(94 * unit))
        pygame.draw.rect(big, color, body.inflate(round(width), round(width)), width=round(width), border_radius=round(19 * unit + width / 2))
        for x, y in PIPS[face]:
            pygame.draw.circle(big, color, (left + x * unit, left + y * unit), 9.5 * unit)

    return ui.smooth((size + pad * 2, size + pad * 2), draw, background=background)


def turned(points, center, degrees: float):
    """points turned around center by degrees, clockwise on the screen."""
    angle = math.radians(degrees)
    cos, sin = math.cos(angle), math.sin(angle)
    cx, cy = center
    return [(cx + (x - cx) * cos - (y - cy) * sin, cy + (x - cx) * sin + (y - cy) * cos) for x, y in points]


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """Two dice, a white one showing 5 and a kept yellow one showing 3."""

    def draw(big: pygame.Surface, scale: int) -> None:
        # Drawn as the web draws it, in a 64 × 64 box.
        unit = rect.width * scale / 64

        def at(x, y):
            return (x * unit, y * unit)

        def die(box, radius, degrees, center, fill, pips, pip_radius, edge=None):
            x, y, size = box
            corner = pygame.Rect(round(x * unit), round(y * unit), round(size * unit), round(size * unit))
            if edge:
                outline = turned(ui.rounded_points(corner.inflate(round(2.5 * unit), round(2.5 * unit)), (radius + 1.25) * unit), at(*center), degrees)
                pygame.draw.polygon(big, edge, outline)
            pygame.draw.polygon(big, fill, turned(ui.rounded_points(corner, radius * unit), at(*center), degrees))
            for point in turned([at(px, py) for px, py in pips], at(*center), degrees):
                pygame.draw.circle(big, PIP, point, pip_radius * unit)

        die((8, 8, 32), 7, -12, (24, 24), theme.WHITE_PIECE, [(16, 16), (32, 16), (24, 24), (16, 32), (32, 32)], 3.3)
        die((27, 27, 30), 7, 14, (42, 42), theme.YELLOW, [(34.5, 34.5), (42, 42), (49.5, 49.5)], 3.1, edge=theme.BOARD)

    surface.blit(ui.smooth(rect.size, draw, background=theme.BOARD), rect.topleft)
