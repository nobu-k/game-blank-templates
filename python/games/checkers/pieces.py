"""The pieces, the badges and the icon, drawn smoothly. Yellow plays solid
pieces and blue plays rings, so the two differ in shape, not only in color.
A king stands on a second piece and wears a crown."""

from __future__ import annotations

import functools
from typing import Callable

import pygame

from games.checkers.model import Piece
from games.shared import theme, ui

#: The color of the dark squares, which the pieces mostly stand on.
SQUARE_DARK = (23, 38, 50)
SQUARE_LIGHT = (50, 75, 96)

#: A crown, in the 24 x 24 box of a piece, and the middle it grows from.
CROWN = ((8.6, 13.3), (8.0, 8.3), (10.3, 10.4), (12.0, 7.5), (13.7, 10.4), (16.0, 8.3), (15.4, 13.3))
CROWN_MIDDLE = (12.0, 10.4)
#: Where the piece under a king stands, and its middle.
BASE_MIDDLE = (12.0, 13.5)
#: How many units of the 24 x 24 box a piece's picture has room for: enough
#: for a crown coming in at almost twice its size, and for the shadow.
CANVAS = 44

COLORS = {"yellow": (theme.YELLOW, theme.YELLOW_INK), "blue": (theme.BLUE, theme.BLUE_INK)}

#: Draws in a piece's 24 x 24 box: at(x, y) is where a point of the box goes, and unit how big a unit is.
Place = Callable[[float, float], tuple[float, float]]


def _body(big: pygame.Surface, player: str, at: Place, unit: float, middle: float, fill, edge) -> None:
    """A piece's body around (12, middle): a disc for yellow, a ring for blue,
    fill with a thin edge, on its own see-through surface."""
    center = at(12, middle)
    clear = (*SQUARE_DARK, 0)
    pygame.draw.circle(big, edge, center, 10.375 * unit)
    pygame.draw.circle(big, fill, center, 9.625 * unit)
    if player == "blue":
        pygame.draw.circle(big, edge, center, 5.775 * unit)
        pygame.draw.circle(big, clear, center, 5.025 * unit)


def _crown(big: pygame.Surface, player: str, at: Place, unit: float) -> None:
    color, ink = COLORS[player]
    points = [at(x, y) for x, y in CROWN]
    if player == "yellow":
        pygame.draw.polygon(big, ink, points)
        return
    pygame.draw.polygon(big, color, points)
    width = max(1, round(0.6 * unit))
    pygame.draw.lines(big, ink, True, points, width)
    for point in points:
        pygame.draw.circle(big, ink, point, width / 2)


def _layer(size: int, part: str, player: str, is_king: bool, grow: float = 1.0) -> pygame.Surface:
    """One part of a piece, size pixels across, in the middle of a see-through
    square of CANVAS units: "base" (a king's lower piece), "body" or "crown".
    grow scales the base and the crown around their own middles."""
    canvas = max(1, round(size * CANVAS / 24))
    color, ink = COLORS[player]

    def paint(big: pygame.Surface, scale: int) -> None:
        unit = size * scale / 24
        offset = (canvas * scale - size * scale) / 2
        middle = BASE_MIDDLE if part == "base" else CROWN_MIDDLE

        def at(x: float, y: float) -> tuple[float, float]:
            if part != "body":
                x = middle[0] + (x - middle[0]) * grow
                y = middle[1] + (y - middle[1]) * grow
            return (offset + x * unit, offset + y * unit)

        if part == "base":
            _body(big, player, at, unit * grow, BASE_MIDDLE[1], ink, ink)
        elif part == "crown":
            _crown(big, player, at, unit * grow)
        else:
            top = 10.5 if is_king else 12
            _body(big, player, at, unit, top, color, ink)
            if player == "yellow":
                # The groove around the middle of a yellow piece.
                pygame.draw.circle(big, ink, at(12, top), 7.025 * unit)
                pygame.draw.circle(big, color, at(12, top), 5.775 * unit)

    return ui.smooth((canvas, canvas), paint, background=SQUARE_DARK)


def _shadow(image: pygame.Surface, lifted: bool) -> pygame.Surface:
    """image with a soft shadow under it: a small one, or a bigger one further
    down for a piece that is picked up."""
    mask = pygame.mask.from_surface(image, 60)
    shadow = mask.to_surface(setcolor=(0, 0, 0, 128 if lifted else 115), unsetcolor=(0, 0, 0, 0))
    shadow = pygame.transform.gaussian_blur(shadow, 4 if lifted else 2)
    result = pygame.Surface(image.get_size(), pygame.SRCALPHA)
    result.blit(shadow, (0, 6 if lifted else 2))
    result.blit(image, (0, 0))
    return result


def _compose(piece: Piece, size: int, crown: float = 1.0) -> pygame.Surface:
    """A piece without its shadow. crown, from 0 to 1, is how far a new king's
    crown and lower piece have come in: from nothing at 1.8 times their size."""
    player, is_king = piece
    body = _layer(size, "body", player, is_king)
    if not is_king:
        return body
    grow = 1.8 - 0.8 * crown
    image = pygame.Surface(body.get_size(), pygame.SRCALPHA)
    for part in ("base", "body", "crown"):
        layer = body if part == "body" else _layer(size, part, player, True, grow)
        if part != "body" and crown < 1:
            layer.set_alpha(round(255 * max(0.0, min(crown, 1.0))))
        image.blit(layer, (0, 0))
    return image


@functools.lru_cache(maxsize=256)
def piece_image(piece: Piece, size: int, shadow: bool = True, lifted: bool = False, bright: bool = False) -> pygame.Surface:
    """A piece size pixels across, in the middle of a see-through square of
    CANVAS units, with its shadow. bright makes it a little lighter, as under
    the mouse."""
    image = _compose(piece, size)
    if bright:
        image = image.copy()
        image.fill((18, 18, 18, 0), special_flags=pygame.BLEND_RGB_ADD)
    return _shadow(image, lifted) if shadow else image


def crowning_image(piece: Piece, size: int, crown: float) -> pygame.Surface:
    """A new king, its crown and lower piece crown of the way in (0 to 1), with its shadow."""
    return _shadow(_compose(piece, size, max(0.0, crown)), False)


def blit_piece(surface: pygame.Surface, image: pygame.Surface, center, scale: float = 1.0, alpha: float = 1.0) -> None:
    """Draws a piece's picture around center, scale times its size and alpha of the way opaque."""
    if scale <= 0 or alpha <= 0:
        return
    if scale != 1:
        width = max(1, round(image.get_width() * scale))
        image = pygame.transform.smoothscale(image, (width, width))
    elif alpha < 1:
        image = image.copy()
    if alpha < 1:
        image.set_alpha(round(255 * alpha))
    surface.blit(image, image.get_rect(center=(round(center[0]), round(center[1]))))


@functools.lru_cache(maxsize=32)
def badge_image(piece: Piece, size: int, radius: int, padding: int) -> pygame.Surface:
    """A piece on a dark square with rounded corners, size pixels across: the
    one beside each name, and on the result panel."""
    image = pygame.Surface((size, size), pygame.SRCALPHA)
    image.fill((*theme.BOARD, 0))
    pygame.draw.rect(image, theme.BOARD, image.get_rect(), border_radius=radius)
    shape = piece_image(piece, size - 2 * padding, shadow=False)
    image.blit(shape, shape.get_rect(center=(size / 2, size / 2)))
    return image


# The icon: a corner of a board, with yellow pieces, blue rings and a yellow king.
ICON_SQUARES = [
    [None, "blue", None],
    ["king", None, "blue"],
    [None, "yellow", None],
]
ICON_CROWN = ((-3.2, 2.2), (-3.6, -1.8), (-1.7, -0.2), (0.0, -3.0), (1.7, -0.2), (3.6, -1.8), (3.2, 2.2))


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """The web version's 64 x 64 icon, scaled to rect."""

    def paint(big: pygame.Surface, scale: int) -> None:
        unit = rect.width * scale / 64
        for y, row in enumerate(ICON_SQUARES):
            for x, content in enumerate(row):
                left, top = (8 + x * 16) * unit, (8 + y * 16) * unit
                color = SQUARE_DARK if (x + y) % 2 == 1 else SQUARE_LIGHT
                pygame.draw.rect(big, color, (round(left), round(top), round(left + 16 * unit) - round(left), round(top + 16 * unit) - round(top)))
                center = (left + 8 * unit, top + 8 * unit)
                if content in ("yellow", "king"):
                    pygame.draw.circle(big, theme.YELLOW, center, 6.5 * unit)
                if content == "blue":
                    pygame.draw.circle(big, theme.BLUE, center, 6.5 * unit, width=round(3 * unit))
                if content == "king":
                    points = [(center[0] + px * unit, center[1] + py * unit) for px, py in ICON_CROWN]
                    pygame.draw.polygon(big, theme.YELLOW_INK, points)

    surface.blit(ui.smooth(rect.size, paint, background=theme.BOARD), rect.topleft)
