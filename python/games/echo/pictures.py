"""Echo's pictures: the pads with their symbols, the glow of a lit pad, the
ring around the pad that was due, and the speaker on the sound button. Each is
drawn bigger and scaled down, for smooth edges, and kept for the next frame."""

from __future__ import annotations

import functools
import math

import pygame

from games.echo.pads import PADS
from games.shared import theme, ui

SCALE = 3

#: The dark blue that an unlit pad mixes its color into, as on the web.
PAD_BASE = (27, 43, 56)

Point = tuple[float, float]


def mix(a, b, amount: float) -> tuple[int, int, int]:
    """amount of color a and the rest of color b, like CSS color-mix()."""
    return tuple(round(x * amount + y * (1 - amount)) for x, y in zip(a, b))


def stroke(canvas: pygame.Surface, points: list[Point], color, width: float, round_ends: bool = True) -> None:
    """A line through points, width pixels wide, with round joins."""
    vectors = [pygame.Vector2(point) for point in points]
    radius = width / 2
    for start, end in zip(vectors, vectors[1:]):
        if start == end:
            continue
        # A band as wide as the line, square to it. (pygame.draw.line makes
        # slanted lines thinner.)
        side = (end - start).normalize().rotate(90) * radius
        pygame.draw.polygon(canvas, color, [start + side, end + side, end - side, start - side])
    joins = vectors if round_ends else vectors[1:-1]
    for point in joins:
        pygame.draw.circle(canvas, color, point, radius)


def draw_arrow(canvas: pygame.Surface, direction: str, center: Point, length: float, width: float, color) -> None:
    """An arrow like ↑, pointing up, right, left or down."""
    angle = {"up": 0, "right": 90, "down": 180, "left": 270}[direction]
    half = length / 2
    head = length * 0.36
    shape = [[(0, half), (0, -half)], [(-head, -half + head), (0, -half), (head, -half + head)]]
    middle = pygame.Vector2(center)
    for line in shape:
        stroke(canvas, [middle + pygame.Vector2(point).rotate(angle) for point in line], color, width)


def label_layout(size: int) -> tuple[int, int, int]:
    """Where the keys of a pad go on it: font size, left and top."""
    font_size = max(12, min(15, round(size * 0.07)))
    return font_size, round(size * 0.11), round(size * 0.09)


@functools.cache
def pad_face(index: int, size: int, look: str) -> pygame.Surface:
    """Pad index, size pixels square, looking 'dark', 'hover' or 'lit'."""
    pad = PADS[index]
    big = size * SCALE
    canvas = pygame.Surface((big, big), pygame.SRCALPHA)
    whole = canvas.get_rect()
    radius = round(big * 0.2)
    if look == "lit":
        fill = pad.color
        pygame.draw.rect(canvas, fill, whole, border_radius=radius)
        ring, ring_width = mix(theme.WHITE, fill, 0.5), 3
        ink = pad.ink
        keys = pad.ink
    else:
        fill = mix(pad.color, PAD_BASE, 0.32 if look == "hover" else 0.2)
        # A darker edge along the bottom, under the ring.
        pygame.draw.rect(canvas, mix((0, 0, 0), fill, 0.22), whole, border_radius=radius)
        pygame.draw.rect(canvas, fill, pygame.Rect(0, 0, big, big - round(4.8 * SCALE)), border_radius=radius)
        ring, ring_width = mix(pad.color, fill, 0.55), 2
        ink = pad.color
        keys = mix(pad.color, theme.WHITE, 0.55)
    pygame.draw.rect(canvas, ring, whole, width=ring_width * SCALE, border_radius=radius)

    # The symbol, 42% as wide as the pad. A line of the same color around it
    # rounds its corners.
    unit = big * 0.42 / 24
    offset = (big - 24 * unit) / 2
    points = [(offset + x * unit, offset + y * unit) for x, y in pad.symbol]
    pygame.draw.polygon(canvas, ink, points)
    stroke(canvas, [*points, points[0]], ink, 1.5 * unit)

    # The keys that press the pad, such as "1 ↑", a little see-through.
    keys = mix(keys, fill, 0.8)
    font_size, left, top = label_layout(size)
    font = ui.font(font_size, bold=True)
    digit_width = font.size(f"{index + 1} ")[0]
    middle = top + font.get_ascent() - font_size * 0.36
    arrow_x = left + digit_width + font_size * 0.4
    draw_arrow(canvas, pad.arrow, (arrow_x * SCALE, middle * SCALE), font_size * 0.7 * SCALE, max(1.2, font_size * 0.085) * SCALE, keys)

    face = pygame.transform.smoothscale(canvas, (size, size))
    face.blit(font.render(str(index + 1), True, keys), (left, top))
    return face


@functools.cache
def halo(index: int, size: int, blur: int) -> pygame.Surface:
    """The glow around a lit pad: its color, blurred blur pixels outward."""
    color = PADS[index].color
    total = size + blur * 2
    surface = pygame.Surface((total, total), pygame.SRCALPHA)
    sigma = blur / 2
    for step in range(blur, 0, -1):
        # Like a CSS box-shadow: half as strong at the pad's edge, fading out.
        alpha = round(204 * 0.5 * math.erfc(step / (sigma * math.sqrt(2))))
        rect = pygame.Rect(blur - step, blur - step, size + step * 2, size + step * 2)
        pygame.draw.rect(surface, (*color, alpha), rect, border_radius=round(size * 0.2) + step)
    return surface


def rounded_outline(rect: pygame.Rect | tuple, radius: float, spacing: float = 1.0) -> list[Point]:
    """Points around a rounded rectangle, clockwise from the top left, about spacing apart."""
    x, y, width, height = rect
    corners = [
        (x + width - radius, y + radius, -90),
        (x + width - radius, y + height - radius, 0),
        (x + radius, y + height - radius, 90),
        (x + radius, y + radius, 180),
    ]
    points: list[Point] = []
    arc_steps = max(4, round(math.pi / 2 * radius / spacing))
    for cx, cy, start in corners:
        for step in range(arc_steps + 1):
            angle = math.radians(start + 90 * step / arc_steps)
            points.append((cx + radius * math.cos(angle), cy + radius * math.sin(angle)))
    points.append(points[0])
    # Fill in the straight sides.
    dense: list[Point] = [points[0]]
    for start, end in zip(points, points[1:]):
        distance = math.dist(start, end)
        count = max(1, round(distance / spacing))
        for step in range(1, count + 1):
            dense.append((start[0] + (end[0] - start[0]) * step / count, start[1] + (end[1] - start[1]) * step / count))
    return dense


@functools.cache
def dashed_ring(size: int) -> pygame.Surface:
    """A white dashed ring, 3 pixels wide, that fills a square size pixels wide."""
    scale = 2
    big = size * scale
    canvas = pygame.Surface((big, big), pygame.SRCALPHA)
    width = 3 * scale
    inset = width / 2
    radius = big * 0.23 - inset
    path = rounded_outline((inset, inset, big - width, big - width), radius)
    dash, gap = 8 * scale, 5 * scale
    walked = 0.0
    run: list[Point] = []
    for start, end in zip(path, path[1:]):
        on = walked % (dash + gap) < dash
        if on:
            run.append(start)
        elif run:
            stroke(canvas, [*run, start], theme.WHITE, width, round_ends=False)
            run = []
        walked += math.dist(start, end)
    if run:
        stroke(canvas, [*run, path[-1]], theme.WHITE, width, round_ends=False)
    return pygame.transform.smoothscale(canvas, (size, size))


@functools.cache
def speaker(size: int, on: bool, color) -> pygame.Surface:
    """The speaker on the sound button, with waves when the sound is on and a cross when it's off."""
    scale = 4
    canvas = pygame.Surface((size * scale, size * scale), pygame.SRCALPHA)
    unit = size * scale / 24

    def at(points):
        return [(x * unit, y * unit) for x, y in points]

    body = at([(4, 9.5), (7.5, 9.5), (12, 5.5), (12, 18.5), (7.5, 14.5), (4, 14.5)])
    pygame.draw.polygon(canvas, color, body)
    stroke(canvas, [*body, body[0]], color, 2 * unit)
    if on:
        for radius, half in ((4.2, 3), (7.8, 5.5)):
            # An arc through (15.5, 12 - half) and (15.5, 12 + half), bulging right.
            x = 15.5 if radius < 5 else 18
            cx = x - math.sqrt(radius * radius - half * half)
            reach = math.asin(half / radius)
            arc = [(cx + radius * math.cos(a), 12 + radius * math.sin(a)) for a in (-reach + 2 * reach * k / 16 for k in range(17))]
            stroke(canvas, at(arc), color, 2 * unit)
    else:
        stroke(canvas, at([(15.5, 9.5), (20.5, 14.5)]), color, 2 * unit)
        stroke(canvas, at([(20.5, 9.5), (15.5, 14.5)]), color, 2 * unit)
    return pygame.transform.smoothscale(canvas, (size, size))


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """The web version's icon: the four pads, with the blue one lit, in a 64 by 64 box."""
    scale = 4
    unit = rect.width * scale / 64
    canvas = pygame.Surface((rect.width * scale, rect.height * scale), pygame.SRCALPHA)
    lit_pad = 1
    for index, pad in enumerate(PADS):
        x = 9 + (index % 2) * 25
        y = 9 + (index // 2) * 25
        is_lit = index == lit_pad
        if is_lit:
            glow = pygame.Rect((x - 2.5) * unit, (y - 2.5) * unit, 26 * unit, 26 * unit)
            pygame.draw.rect(canvas, (*pad.color, 89), glow, border_radius=round(7 * unit))
        face = pygame.Rect(x * unit, y * unit, 21 * unit, 21 * unit)
        pygame.draw.rect(canvas, (*pad.color, 255 if is_lit else 89), face, border_radius=round(5 * unit))
        points = [((x + 3.3 + px * 0.6) * unit, (y + 3.3 + py * 0.6) * unit) for px, py in pad.symbol]
        pygame.draw.polygon(canvas, pad.ink if is_lit else pad.color, points)
    surface.blit(pygame.transform.smoothscale(canvas, rect.size), rect)
