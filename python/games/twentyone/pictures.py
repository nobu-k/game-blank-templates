"""How the cards, the suits and the chip look: drawn as on the web, at three
times the size and then scaled down, so the edges come out smooth."""

from __future__ import annotations

import functools
import math

import pygame

from games.shared import theme, ui
from games.shared.theme import mix

#: Everything is drawn this many times bigger, then scaled down.
SCALE = 3


PAPER = (251, 252, 253)
BACK = (143, 38, 34)
BACK_LINE = (217, 100, 92)
CHIP_MIDDLE = (255, 246, 218)
CHIP_TEXT = (74, 50, 0)

#: Each suit's color, and a darker ink for its outline and its letters.
SUIT_COLORS = {
    "spades": ((58, 79, 97), (22, 36, 47)),
    "hearts": (theme.RED, theme.RED_INK),
    "diamonds": (theme.BLUE, theme.BLUE_INK),
    "clubs": (theme.GREEN, theme.GREEN_INK),
}

#: Each suit in a 24 × 24 box, as on the web: an outline that starts at a
#: point and goes on with lines (x, y) and curves (x1, y1, x2, y2, x, y), and
#: circles (x, y, radius).
SUIT_SHAPES = {
    "spades": (
        [
            (12, 2.5),
            (14.6, 6, 21, 9.6, 21, 14.2),
            (21, 16.8, 19, 18.6, 16.6, 18.6),
            (15, 18.6, 13.7, 17.8, 13, 16.6),
            (13.3, 18.6, 14.1, 20, 15.8, 21),
            (8.2, 21),
            (9.9, 20, 10.7, 18.6, 11, 16.6),
            (10.3, 17.8, 9, 18.6, 7.4, 18.6),
            (5, 18.6, 3, 16.8, 3, 14.2),
            (3, 9.6, 9.4, 6, 12, 2.5),
        ],
        [],
    ),
    "hearts": (
        [
            (12, 20.8),
            (9, 17.8, 3, 14, 3, 9.1),
            (3, 6.2, 5.1, 4, 7.7, 4),
            (9.6, 4, 11.2, 5.1, 12, 6.8),
            (12.8, 5.1, 14.4, 4, 16.3, 4),
            (18.9, 4, 21, 6.2, 21, 9.1),
            (21, 14, 15, 17.8, 12, 20.8),
        ],
        [],
    ),
    "diamonds": (
        [
            (12, 2.2),
            (13.9, 5.6, 16.6, 8.8, 19.6, 12),
            (16.6, 15.2, 13.9, 18.4, 12, 21.8),
            (10.1, 18.4, 7.4, 15.2, 4.4, 12),
            (7.4, 8.8, 10.1, 5.6, 12, 2.2),
        ],
        [],
    ),
    "clubs": (
        [
            (10.9, 12),
            (13.1, 12),
            (13.3, 16, 14.3, 18.9, 16.2, 21),
            (7.8, 21),
            (9.7, 18.9, 10.7, 16, 10.9, 12),
        ],
        [(12, 7.4, 4.3), (7.1, 13.6, 4.3), (16.9, 13.6, 4.3)],
    ),
}


@functools.cache
def outline_points(suit: str) -> list[tuple[float, float]]:
    """A suit's outline as a list of points, its curves cut into short lines."""
    outline = SUIT_SHAPES[suit][0]
    points = [outline[0]]
    for segment in outline[1:]:
        if len(segment) == 2:
            points.append(segment)
            continue
        x0, y0 = points[-1]
        x1, y1, x2, y2, x3, y3 = segment
        for step in range(1, 13):
            t = step / 12
            u = 1 - t
            points.append((
                u * u * u * x0 + 3 * u * u * t * x1 + 3 * u * t * t * x2 + t * t * t * x3,
                u * u * u * y0 + 3 * u * u * t * y1 + 3 * u * t * t * y2 + t * t * t * y3,
            ))
    return points


def draw_suit(surface: pygame.Surface, suit: str, x: float, y: float, scale: float, fill, ink=None, stroke: float = 0.0) -> None:
    """Draws a suit with its 24 × 24 box at (x, y), scale pixels to a unit.
    With ink, an outline stroke wide (in the box's units) goes under the fill,
    so half of it shows."""
    if suit not in SUIT_SHAPES:
        return
    points = [(x + px * scale, y + py * scale) for px, py in outline_points(suit)]
    circles = [(x + cx * scale, y + cy * scale, r * scale) for cx, cy, r in SUIT_SHAPES[suit][1]]
    if ink is not None and stroke > 0:
        half = stroke * scale / 2
        pygame.draw.lines(surface, ink, True, points, max(1, round(half * 2)))
        for point in points:
            pygame.draw.circle(surface, ink, point, half)
        for cx, cy, r in circles:
            pygame.draw.circle(surface, ink, (cx, cy), r + half)
    pygame.draw.polygon(surface, fill, points)
    for cx, cy, r in circles:
        pygame.draw.circle(surface, fill, (cx, cy), r)


def spaced_text(surface: pygame.Surface, string: str, size: float, color, x: float, baseline: float, spacing: float = 0.0, anchor: str = "left") -> float:
    """Bold text one letter at a time, spacing (in ems) apart, on a baseline.
    anchor is left or center. Returns its width."""
    font = ui.font(max(1, round(size)), bold=True)
    widths = [font.size(letter)[0] for letter in string]
    width = sum(widths) + spacing * size * (len(string) - 1)
    left = x - width / 2 if anchor == "center" else x
    top = baseline - font.get_ascent()
    for letter, letter_width in zip(string, widths):
        surface.blit(font.render(letter, True, color), (round(left), round(top)))
        left += letter_width + spacing * size
    return width


def card_size(width: int) -> tuple[int, int]:
    return width, round(width * 1.4)


@functools.lru_cache(maxsize=256)
def card_face(rank: int, suit: str, label: str, width: int) -> pygame.Surface:
    """The front of a card, drawn as the web draws its 50 × 70 box."""
    width, height = card_size(width)
    big = pygame.Surface((width * SCALE, height * SCALE), pygame.SRCALPHA)
    unit = width * SCALE / 50
    pygame.draw.rect(big, PAPER, big.get_rect(), border_radius=round(3.5 * unit))
    fill, ink = SUIT_COLORS.get(suit, SUIT_COLORS["spades"])

    # One corner: the label, and the suit under it. The other is the same, upside down.
    corner = pygame.Surface(big.get_size(), pygame.SRCALPHA)
    spaced_text(corner, label, 12.5 * unit, ink, 4.6 * unit, 13.6 * unit, spacing=-0.06)
    draw_suit(corner, suit, 4 * unit, 16.2 * unit, 0.36 * unit, fill)
    big.blit(corner, (0, 0))
    big.blit(pygame.transform.rotate(corner, 180), (0, 0))

    # The middle: a big suit, or a frame with the letter for J, Q and K.
    if rank in (11, 12, 13):
        frame = pygame.Rect(round(13.5 * unit), round(11.5 * unit), round(23 * unit), round(47 * unit))
        pygame.draw.rect(big, mix(PAPER, fill, 0.14), frame, border_radius=round(3 * unit))
        pygame.draw.rect(big, ink, frame, width=max(1, round(0.7 * unit)), border_radius=round(3 * unit))
        pips = pygame.Surface(big.get_size(), pygame.SRCALPHA)
        draw_suit(pips, suit, 20.5 * unit, 14.5 * unit, 0.375 * unit, fill, ink, 0.9)
        big.blit(pips, (0, 0))
        big.blit(pygame.transform.rotate(pips, 180), (0, 0))
        spaced_text(big, label, 19 * unit, ink, 25 * unit, 41.8 * unit, anchor="center")
    else:
        scale = 1.45 if rank == 1 else 1.05
        draw_suit(big, suit, (25 - 12 * scale) * unit, (35 - 12 * scale) * unit, scale * unit, fill, ink, 0.9)
    return ui.scale_down(big, (width, height), solid=True)


@functools.lru_cache(maxsize=16)
def card_back(width: int) -> pygame.Surface:
    """Every back is the same: dots inside a white border."""
    width, height = card_size(width)
    big = pygame.Surface((width * SCALE, height * SCALE), pygame.SRCALPHA)
    rect = big.get_rect()
    radius = round(rect.width * 0.07)
    pygame.draw.rect(big, BACK, rect, border_radius=radius)
    step = rect.width * 0.18
    dot = mix(BACK, theme.WHITE, 0.2)
    for col in range(-3, 4):
        for row in range(-4, 5):
            pygame.draw.circle(big, dot, (rect.centerx + col * step, rect.centery + row * step), rect.width * 0.029)
    pygame.draw.rect(big, BACK_LINE, rect, width=round(rect.width * 0.075), border_radius=radius)
    pygame.draw.rect(big, PAPER, rect, width=round(rect.width * 0.055), border_radius=radius)
    return ui.scale_down(big, (width, height), solid=True)


#: How far a shadow reaches past what casts it.
SHADOW_MARGIN = 12


@functools.lru_cache(maxsize=64)
def shadow(width: int, height: int, radius: int, drop: int = 3, blur: int = 4, alpha: int = 70) -> pygame.Surface:
    """A soft shadow for a rounded rectangle, SHADOW_MARGIN bigger on every side."""
    surface = pygame.Surface((width + SHADOW_MARGIN * 2, height + SHADOW_MARGIN * 2), pygame.SRCALPHA)
    pygame.draw.rect(surface, (0, 0, 0, alpha), (SHADOW_MARGIN, SHADOW_MARGIN + drop, width, height), border_radius=radius)
    return pygame.transform.gaussian_blur(surface, blur)


def card_shadow(width: int) -> pygame.Surface:
    width, height = card_size(width)
    return shadow(width, height, round(width * 0.07))


@functools.lru_cache(maxsize=32)
def chip(diameter: int, label: str) -> pygame.Surface:
    """Your bet: a yellow chip with white stripes around its edge, in a 40 × 40 box."""
    big = pygame.Surface((diameter * SCALE, diameter * SCALE), pygame.SRCALPHA)
    unit = diameter * SCALE / 40
    center = (20 * unit, 20 * unit)
    pygame.draw.circle(big, theme.YELLOW, center, 19 * unit)
    for stripe in range(8):
        start = math.radians(stripe * 45)
        angles = [start + math.radians(22.5) * step / 6 for step in range(7)]
        outer = [(center[0] + math.cos(a) * 17.25 * unit, center[1] + math.sin(a) * 17.25 * unit) for a in angles]
        inner = [(center[0] + math.cos(a) * 13.75 * unit, center[1] + math.sin(a) * 13.75 * unit) for a in reversed(angles)]
        pygame.draw.polygon(big, theme.WHITE, outer + inner)
    pygame.draw.circle(big, theme.YELLOW_INK, center, 12.4 * unit)
    pygame.draw.circle(big, CHIP_MIDDLE, center, 11.6 * unit)
    spaced_text(big, label, 12.5 * unit, CHIP_TEXT, 20 * unit, 25 * unit, anchor="center")
    return ui.scale_down(big, (diameter, diameter), solid=True)


def draw_chip(surface: pygame.Surface, center: tuple[float, float], diameter: int, label: str) -> None:
    surface.blit(shadow(diameter, diameter, diameter // 2, drop=2, blur=3, alpha=90), (round(center[0] - diameter / 2 - SHADOW_MARGIN), round(center[1] - diameter / 2 - SHADOW_MARGIN)))
    surface.blit(chip(diameter, label), (round(center[0] - diameter / 2), round(center[1] - diameter / 2)))


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """Two cards fanned out: a king of hearts behind an ace of spades."""
    size = rect.width * SCALE
    unit = size / 64
    big = pygame.Surface((size, size), pygame.SRCALPHA)
    for left, label, suit, turn in [(11, "K", "hearts", -11), (23, "A", "spades", 9)]:
        fill, ink = SUIT_COLORS[suit]
        # The card on a layer whose middle is the point it turns around, (32, 54).
        layer = pygame.Surface((round(128 * unit), round(128 * unit)), pygame.SRCALPHA)
        dx, dy = 32 * unit, 10 * unit
        card = pygame.Rect(round(left * unit + dx), round(11 * unit + dy), round(30 * unit), round(42 * unit))
        pygame.draw.rect(layer, mix(theme.WHITE, (13, 22, 29), 0.35), card.inflate(round(unit), round(unit)), border_radius=round(4.5 * unit))
        pygame.draw.rect(layer, theme.WHITE, card.inflate(-round(unit), -round(unit)), border_radius=round(3.5 * unit))
        spaced_text(layer, label, 10 * unit, ink, (left + 3.5) * unit + dx, 22 * unit + dy)
        draw_suit(layer, suit, (left + 6) * unit + dx, 24 * unit + dy, 0.75 * unit, fill, ink, 1.2)
        turned = pygame.transform.rotate(layer, -turn)
        big.blit(turned, turned.get_rect(center=(round(32 * unit), round(54 * unit))))
    surface.blit(pygame.transform.smoothscale(big, rect.size), rect.topleft)
