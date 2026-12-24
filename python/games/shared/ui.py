"""Drawing helpers shared by the games: text, buttons, panels and symbols."""

from __future__ import annotations

import functools
import math
import re
from typing import Callable, NamedTuple, Sequence

import pygame

from games.shared import theme

SANS = "notosans,dejavusans,segoeui,helveticaneue,helvetica,arial"
MONO = "dejavusansmono,notosansmono,menlo,consolas,couriernew"

#: Characters the usual font may lack, such as the suits in "Q♥" and the minus
#: sign, and fonts that have them: text(..., symbols=True) takes them from there.
SYMBOLS = set("♠♥♦♣−")
SYMBOL_FONTS = "dejavusans,segoeuisymbol,applesymbols,notosanssymbols2,freesans"


@functools.cache
def font(size: int, bold: bool = False, mono: bool = False) -> pygame.font.Font:
    return pygame.font.SysFont(MONO if mono else SANS, size, bold=bold)


@functools.cache
def symbol_font(size: int, bold: bool = False) -> pygame.font.Font:
    return pygame.font.SysFont(SYMBOL_FONTS, size, bold=bold)


def _symbol_line(line: str, size: int, color, bold: bool, mono: bool):
    """One line in runs of the usual font and of symbol_font for SYMBOLS:
    the images and their fonts, the common ascent, and the line's size."""
    runs: list[tuple[pygame.font.Font, str]] = []
    for letter in line:
        each = symbol_font(size, bold) if letter in SYMBOLS else font(size, bold, mono)
        if runs and runs[-1][0] is each:
            runs[-1] = (each, runs[-1][1] + letter)
        else:
            runs.append((each, letter))
    ascent = max((each.get_ascent() for each, _ in runs), default=0)
    images = [(each, each.render(run, True, color)) for each, run in runs]
    height = max((ascent - each.get_ascent() + image.get_height() for each, image in images), default=0)
    return images, ascent, sum(image.get_width() for _, image in images), height


def _symbol_text(surface: pygame.Surface, string: str, size: int, color, pos, anchor: str, bold: bool, mono: bool) -> pygame.Rect:
    lines = [_symbol_line(line, size, color, bold, mono) for line in string.split("\n")]
    rect = pygame.Rect(0, 0, max(width for _, _, width, _ in lines), sum(height for _, _, _, height in lines))
    setattr(rect, anchor, pos)
    y = rect.y
    for images, ascent, _, height in lines:
        x = rect.x
        for each, image in images:
            surface.blit(image, (x, y + ascent - each.get_ascent()))
            x += image.get_width()
        y += height
    return rect


def text(
    surface: pygame.Surface,
    string: str,
    size: int,
    color,
    pos: tuple[int, int],
    anchor: str = "topleft",
    bold: bool = False,
    mono: bool = False,
    wrap: int = 0,
    symbols: bool = False,
) -> pygame.Rect:
    """Draws text and returns where it went. With wrap, lines break at that width.
    With symbols, SYMBOLS such as card suits come from a font that has them
    (lines break only at \\n then)."""
    if symbols:
        return _symbol_text(surface, string, size, color, pos, anchor, bold, mono)
    images = [
        font(size, bold, mono).render(line or " ", True, color, None, wrap)
        for line in string.split("\n")
    ]
    width = max(image.get_width() for image in images)
    height = sum(image.get_height() for image in images)
    rect = pygame.Rect(0, 0, width, height)
    setattr(rect, anchor, pos)
    y = rect.y
    for image in images:
        surface.blit(image, (rect.x, y))
        y += image.get_height()
    return rect


def text_size(string: str, size: int, bold: bool = False, mono: bool = False, symbols: bool = False) -> tuple[int, int]:
    """How big text is, on one line. With symbols, as text(..., symbols=True) draws it."""
    if symbols:
        return _symbol_text(pygame.Surface((1, 1)), string, size, theme.TEXT, (0, 0), "topleft", bold, mono).size
    return font(size, bold, mono).size(string)


class Button:
    """A button that runs `action` when clicked. Place it by setting `rect`.
    min_width keeps it at least that wide, for a label that changes."""

    def __init__(self, label: str, action: Callable[[], None], primary: bool = False, min_width: int = 0):
        self.label = label
        self.action = action
        self.primary = primary
        self.min_width = min_width
        self.enabled = True
        self.selected = False
        self.rect = pygame.Rect(0, 0, 0, 0)

    def width(self) -> int:
        return max(44, self.min_width, text_size(self.label, 16, bold=True)[0] + 32)

    def handle(self, event: pygame.event.Event) -> bool:
        """Runs the action if the event is a click on this button."""
        if (
            event.type == pygame.MOUSEBUTTONDOWN
            and event.button == 1
            and self.enabled
            and self.rect.collidepoint(event.pos)
        ):
            self.action()
            return True
        return False

    def draw(self, surface: pygame.Surface) -> None:
        hovered = self.enabled and self.rect.collidepoint(pygame.mouse.get_pos())
        filled = self.primary or self.selected
        fill = theme.ACCENT if filled else theme.CONTROL
        edge = theme.ACCENT if filled or hovered else theme.CONTROL_EDGE
        label = theme.ON_ACCENT if filled else theme.TEXT
        if not self.enabled:
            fill, edge, label = theme.PAGE, theme.CONTROL_EDGE, theme.CONTROL_EDGE
        pygame.draw.rect(surface, fill, self.rect, border_radius=10)
        pygame.draw.rect(surface, edge, self.rect, width=1, border_radius=10)
        text(surface, self.label, 16, label, self.rect.center, "center", bold=True)

    def draw_faded(self, surface: pygame.Surface) -> None:
        """The button at 45% opacity over the page, still showing whether it's
        selected: for a choice that can't be changed right now."""
        filled = self.primary or self.selected
        fill = theme.ACCENT if filled else theme.CONTROL
        edge = theme.ACCENT if filled else theme.CONTROL_EDGE
        label = theme.ON_ACCENT if filled else theme.TEXT
        background = theme.mix(theme.PAGE, fill, 0.45)
        pygame.draw.rect(surface, background, self.rect, border_radius=10)
        pygame.draw.rect(surface, theme.mix(theme.PAGE, edge, 0.45), self.rect, width=1, border_radius=10)
        text(surface, self.label, 16, theme.mix(background, label, 0.45), self.rect.center, "center", bold=True)


class Choice(Button):
    """One option of a choice row: a button as narrow as its label allows."""

    def width(self) -> int:
        return max(40, self.min_width, text_size(self.label, 16, bold=True)[0] + 24)


def enter_key(surface: pygame.Surface, rect: pygame.Rect, color) -> None:
    """The return key's arrow, ↵, in the middle of rect."""
    x, y = rect.centerx, rect.centery
    pygame.draw.lines(surface, color, False, [(x + 3, y - 4), (x + 3, y + 1), (x - 2, y + 1)], 1)
    pygame.draw.polygon(surface, color, [(x - 4, y + 1), (x - 1, y - 2), (x - 1, y + 4)])


class KeyButton(Button):
    """A button with its key in a small box after the label, as in Hit [H].
    key is a letter, or "enter" for the return key's arrow."""

    KEY_WIDTH = 18

    def __init__(self, label: str, key: str, action: Callable[[], None], primary: bool = False, min_width: int = 68):
        super().__init__(label, action, primary, min_width=min_width)
        self.key = key

    def width(self) -> int:
        return max(self.min_width, text_size(self.label, 16, bold=True)[0] + 8 + self.KEY_WIDTH + 32)

    def draw(self, surface: pygame.Surface) -> None:
        label, self.label = self.label, ""
        super().draw(surface)
        self.label = label
        filled = self.primary or self.selected
        color, background = (theme.ON_ACCENT, theme.ACCENT) if filled else (theme.TEXT, theme.CONTROL)
        if not self.enabled:
            color, background = theme.CONTROL_EDGE, theme.PAGE
        label_width = text_size(label, 16, bold=True)[0]
        left = self.rect.centerx - (label_width + 8 + self.KEY_WIDTH) // 2
        text(surface, label, 16, color, (left, self.rect.centery), "midleft", bold=True)
        key = pygame.Rect(left + label_width + 8, self.rect.centery - 9, self.KEY_WIDTH, 18)
        faded = theme.mix(background, color, 0.55)
        pygame.draw.rect(surface, faded, key, width=1, border_radius=4)
        if self.key == "enter":
            enter_key(surface, key, faded)
        else:
            text(surface, self.key, 12, faded, key.center, "center", bold=True)


def layout_row(buttons: list[Button], x: int, y: int, height: int = 40, gap: int = 8, align: str = "left") -> int:
    """Places buttons side by side, starting at x (or ending there, for align='right'). Returns the far edge."""
    total = sum(button.width() for button in buttons) + gap * (len(buttons) - 1)
    left = x - total if align == "right" else x
    for button in buttons:
        button.rect = pygame.Rect(left, y, button.width(), height)
        left += button.width() + gap
    return x - total if align == "right" else left - gap


def choice_row(
    surface: pygame.Surface,
    label: str,
    choices: Sequence[Button],
    x: int,
    y: int,
    selected: int | None = None,
    enabled: bool | Sequence[bool] = True,
    align: str = "left",
    gap: int = 6,
    label_gap: int = 10,
) -> int:
    """A label and a row of buttons to pick one of, such as Players 1 2.

    selected is the index of the picked one, which is highlighted (None leaves
    each button's .selected as it is). While not enabled the buttons can't be
    clicked and show faded, the picked one still visible; enabled can also be a
    list with one for each button, to disable some of them. The label starts at
    x and the buttons follow it; with align='right' the buttons end at x and
    the label comes before them. Returns the far edge: the right of the last
    button, or for align='right' the left of the label. Use ui.Choice buttons
    for narrow ones."""
    for index, button in enumerate(choices):
        if selected is not None:
            button.selected = index == selected
        button.enabled = enabled if isinstance(enabled, bool) else bool(enabled[index])
    if align == "right":
        left = layout_row(list(choices), x, y, gap=gap, align="right")
        edge = text(surface, label, 16, theme.MUTED, (left - label_gap, y + 20), "midright").left
    else:
        name = text(surface, label, 16, theme.MUTED, (x, y + 20), "midleft")
        edge = layout_row(list(choices), name.right + label_gap, y, gap=gap)
    for button in choices:
        if button.enabled:
            button.draw(surface)
        else:
            button.draw_faded(surface)
    return edge


#: The size of a stat's icon in the header.
STAT_ICON = 15


class Stat(NamedTuple):
    """One number in a game's header.

    suffix goes small after the value, as in 3/10. icon(surface, center, size)
    draws a small picture in front of the label. active, from 0 to 1, draws a
    line under the stat, such as for whose turn it is."""

    label: str
    value: str
    suffix: str | None = None
    icon: Callable[[pygame.Surface, tuple[float, float], int], None] | None = None
    active: float = 0.0


def header(surface: pygame.Surface, rect: pygame.Rect, title: str, stats: Sequence[Stat | tuple[str, str]]) -> int:
    """Draws a game's title on the left and its numbers on the right: each a
    Stat or a (label, value) pair. Returns the bottom."""
    text(surface, title, 30, theme.TEXT, (rect.x, rect.y + 58), "bottomleft", bold=True)
    x = rect.right
    for stat in reversed(stats):
        stat = stat if isinstance(stat, Stat) else Stat(*stat)
        icon = STAT_ICON + 4 if stat.icon else 0
        value_width = text_size(stat.value, 24, bold=True)[0]
        if stat.suffix:
            value_width += 1 + text_size(stat.suffix, 14, bold=True)[0]
        width = max(56, value_width, icon + text_size(stat.label, 14)[0])
        x -= width
        if stat.icon:
            stat.icon(surface, (x + STAT_ICON / 2, rect.y + 24), STAT_ICON)
        text(surface, stat.label, 14, theme.MUTED, (x + icon, rect.y + 14))
        value = text(surface, stat.value, 24, theme.TEXT, (x, rect.y + 32), bold=True)
        if stat.suffix:
            # On the value's baseline.
            y = rect.y + 32 + font(24, True).get_ascent() - font(14, True).get_ascent()
            text(surface, stat.suffix, 14, theme.MUTED, (value.right + 1, y), bold=True)
        if stat.active > 0:
            pygame.draw.rect(surface, theme.mix(theme.PAGE, theme.ACCENT, stat.active), (x, rect.y + 63, width, 3), border_radius=2)
        x -= 24
    return rect.y + 66


def board_frame(surface: pygame.Surface, rect: pygame.Rect, padding: int = 10) -> pygame.Rect:
    """Draws the dark frame around a board and returns the area inside it."""
    pygame.draw.rect(surface, theme.BOARD, rect.inflate(padding * 2, padding * 2), border_radius=14)
    return rect


class Picture(NamedTuple):
    """Something a result panel shows in place of the score: its size, and
    draw(surface, rect), which draws it into a rect of that size."""

    width: int
    height: int
    draw: Callable[[pygame.Surface, pygame.Rect], None]


def result_panel(
    surface: pygame.Surface,
    over: pygame.Rect,
    title: str,
    lines: list[str],
    score: str | None,
    badge: str | None,
    button: Button | None = None,
    *,
    unit: str | None = None,
    notes: Sequence[str] = (),
    buttons: Sequence[Button] = (),
    picture: Picture | None = None,
    primary: int | None = None,
) -> pygame.Rect:
    """The panel shown over the board when a game ends, sized to what it holds.

    Under the title and the lines comes the score, or a picture in its place;
    then a unit after the score, small and muted (12 "of 71"), and a badge
    such as "New best". notes are small lines under the score. Then the
    button, or a row of buttons (make the first one primary, or say which
    with primary, an index: the others are then plain); their actions say
    which was pressed. Returns where the panel went."""
    buttons = list(buttons) if buttons else [button] if button else []
    if primary is not None:
        for index, each in enumerate(buttons):
            each.primary = index == primary
    badge_width = text_size(badge, 13, bold=True)[0] + 18 + 10 if badge else 0
    unit_width = text_size(unit, 20, bold=True)[0] + 8 if unit else 0
    score_height = text_size(" ", 34, bold=True)[1]
    if picture:
        main_width, main_height = picture.width, picture.height
    elif score:
        main_width, main_height = text_size(score, 34, bold=True)[0] + unit_width, score_height
    else:
        main_width = main_height = 0
    score_width = main_width + badge_width if main_width else 0
    buttons_width = sum(each.width() for each in buttons) + 8 * (len(buttons) - 1)
    widths = [text_size(title, 22, bold=True)[0], score_width, buttons_width, 220]
    widths += [text_size(line, 16)[0] for line in lines] + [text_size(note, 14)[0] for note in notes]
    height = 60 + 22 * len(lines) + (48 - score_height + main_height if picture or score else 0)
    height += (20 * len(notes) + 8 if notes else 0) + 56
    rect = pygame.Rect(0, 0, max(widths) + 64, height)
    rect.center = over.center
    shadow = rect.move(0, 8)
    pygame.draw.rect(surface, (8, 14, 20), shadow, border_radius=14)
    pygame.draw.rect(surface, theme.CONTROL, rect, border_radius=14)
    y = rect.y + 20
    y = text(surface, title, 22, theme.TEXT, (rect.centerx, y), "midtop", bold=True).bottom + 4
    for line in lines:
        y = text(surface, line, 16, theme.MUTED, (rect.centerx, y), "midtop").bottom
    if picture or score:
        # The score (or the picture), its unit and its badge, centered together.
        left = rect.centerx - score_width // 2
        if picture:
            score_rect = pygame.Rect(left, y + 6, picture.width, picture.height)
            picture.draw(surface, score_rect)
        else:
            score_rect = text(surface, score, 34, theme.TEXT, (left, y + 6), "topleft", bold=True)
            if unit:
                text(surface, unit, 20, theme.MUTED, (score_rect.right + 8, score_rect.bottom - 8), "bottomleft", bold=True)
        if badge:
            badge_rect = pygame.Rect(left + main_width + 10, score_rect.centery - 12, badge_width - 10, 24)
            pygame.draw.rect(surface, theme.YELLOW, badge_rect, border_radius=12)
            text(surface, badge, 13, (74, 50, 0), badge_rect.center, "center", bold=True)
        y = score_rect.bottom
    if notes:
        y += 4
        for note in notes:
            y = text(surface, note, 14, theme.MUTED, (rect.centerx, y), "midtop").bottom
        y += 4
    layout_row(buttons, rect.centerx - buttons_width // 2, y + 12)
    for each in buttons:
        each.draw(surface)
    return rect


#: One symbol for each color in theme.PIECES, and for theme.PIECES_SIX.
SHAPES = ["circle", "diamond", "square", "triangle", "plus"]
SHAPES_SIX = [*SHAPES, "star"]


def symbol(surface: pygame.Surface, shape: str, color, rect: pygame.Rect) -> None:
    """Draws a simple shape filling about half of rect: circle, diamond, square,
    triangle, plus, cross, star or ring."""
    cx, cy = rect.center
    r = rect.width * 0.27
    if shape == "circle":
        pygame.draw.circle(surface, color, (cx, cy), r)
    elif shape == "diamond":
        pygame.draw.polygon(surface, color, [(cx, cy - r * 1.25), (cx + r * 1.25, cy), (cx, cy + r * 1.25), (cx - r * 1.25, cy)])
    elif shape == "square":
        pygame.draw.rect(surface, color, pygame.Rect(cx - r, cy - r, r * 2, r * 2))
    elif shape == "triangle":
        pygame.draw.polygon(surface, color, [(cx, cy - r * 1.15), (cx + r * 1.2, cy + r * 0.95), (cx - r * 1.2, cy + r * 0.95)])
    elif shape == "plus":
        t = r * 0.45
        s = r * 1.25
        pygame.draw.rect(surface, color, pygame.Rect(cx - t, cy - s, t * 2, s * 2))
        pygame.draw.rect(surface, color, pygame.Rect(cx - s, cy - t, s * 2, t * 2))
    elif shape == "cross":
        # The plus, turned by 45 degrees.
        t = r * 0.45
        s = r * 1.3
        outline = [(t, s), (-t, s), (-t, t), (-s, t), (-s, -t), (-t, -t), (-t, -s), (t, -s), (t, -t), (s, -t), (s, t), (t, t)]
        turn = math.sqrt(0.5)
        pygame.draw.polygon(surface, color, [(cx + (x - y) * turn, cy + (x + y) * turn) for x, y in outline])
    elif shape == "star":
        points = []
        for index in range(10):
            reach = r * (1.35 if index % 2 == 0 else 0.6)
            angle = -math.pi / 2 + index * math.pi / 5
            points.append((cx + math.cos(angle) * reach, cy + math.sin(angle) * reach + r * 0.1))
        pygame.draw.polygon(surface, color, points)
    elif shape == "ring":
        pygame.draw.circle(surface, color, (cx, cy), r * 1.15, width=max(1, round(r * 0.5)))


# Pills: a count or a word on a rounded label, such as a hand's total.


def pill_width(string: str, size: int, padding: float = 0.5) -> int:
    """How wide pill() makes a pill: padding times size on each side of the text, at least size * 2."""
    return round(max(size * 2, text_size(string, size, bold=True, symbols=True)[0] + size * padding * 2))


def pill(surface: pygame.Surface, string: str, size: int, color, fill, left: float, middle: float, padding: float = 0.5) -> float:
    """Bold text in a rounded pill of fill, its left edge at left and its middle
    at middle, such as a hand's total. Returns its right edge."""
    text_height = text_size(string, size, bold=True)[1]
    rect = pygame.Rect(round(left), round(middle - text_height / 2 - size * 0.1), pill_width(string, size, padding), round(text_height + size * 0.2))
    pygame.draw.rect(surface, fill, rect, border_radius=rect.height // 2)
    text(surface, string, size, color, rect.center, "center", bold=True, symbols=True)
    return rect.right


def popped(surface: pygame.Surface, image: pygame.Surface, place: pygame.Rect, t: float) -> None:
    """Draws image centered on place, popping in as t goes from 0 to 1: from
    nothing and a little smaller to all there. Nothing before 0."""
    if t <= 0:
        return
    if t < 1:
        grow = 0.85 + 0.15 * theme.ease_out(t)
        image = pygame.transform.smoothscale(image, (max(1, round(place.width * grow)), max(1, round(place.height * grow))))
        image.set_alpha(round(255 * theme.ease_out(t)))
    surface.blit(image, image.get_rect(center=place.center))


# Smooth edges: pygame draws shapes with jagged edges, so draw them bigger and
# scale them down.

#: How many times bigger smooth() draws, unless told otherwise.
SMOOTH = 4


def canvas(size: tuple[int, int], scale: int = SMOOTH, background=(0, 0, 0)) -> pygame.Surface:
    """A see-through surface scale times as big as size, to draw on and then
    scale_down. It is filled with background at alpha 0: scaling down mixes the
    color of see-through pixels into the edges, so give it the color the
    picture goes on, or the edges shift color (dark fringes, by default)."""
    big = pygame.Surface((max(1, size[0]) * scale, max(1, size[1]) * scale), pygame.SRCALPHA)
    big.fill((*background[:3], 0))
    return big


def scale_down(big: pygame.Surface, size: tuple[int, int], solid: bool = False) -> pygame.Surface:
    """big scaled down to size, smoothly. Scaling down leaves solid parts a
    little see-through (alpha 253), which shows where pictures overlap, such
    as cards in a hand: solid lifts every pixel's alpha by 3 to make them
    solid again."""
    image = pygame.transform.smoothscale(big, (max(1, size[0]), max(1, size[1])))
    if solid:
        image.fill((0, 0, 0, 3), special_flags=pygame.BLEND_RGBA_ADD)
    return image


def smooth(size: tuple[int, int], draw: Callable[[pygame.Surface, int], None], scale: int = SMOOTH, background=(0, 0, 0), solid: bool = False) -> pygame.Surface:
    """A picture size pixels big with smooth edges: draw(big, scale) draws it on
    a canvas(size, scale, background), which is then scale_down'ed."""
    big = canvas(size, scale, background)
    draw(big, scale)
    return scale_down(big, size, solid)


# Dashed outlines. Points about a pixel apart go around each shape, clockwise
# from the top left; dashed_line draws dash of them, leaves out gap, and so on.


def rounded_points(rect: pygame.Rect, radius: float) -> list[tuple[float, float]]:
    """Points about a pixel apart around a rounded rectangle, clockwise from
    the left end of its top edge, along the middle of its outermost pixels."""
    left, top, right, bottom = rect.left + 0.5, rect.top + 0.5, rect.right - 0.5, rect.bottom - 0.5
    r = max(0.0, min(radius, (right - left) / 2, (bottom - top) / 2))
    points: list[tuple[float, float]] = []

    def line(start, end):
        steps = max(1, round(math.dist(start, end)))
        points.extend((start[0] + (end[0] - start[0]) * i / steps, start[1] + (end[1] - start[1]) * i / steps) for i in range(steps))

    def arc(center, start_angle):
        steps = max(1, round(r * math.pi / 2))
        for i in range(steps):
            angle = start_angle + math.pi / 2 * i / steps
            points.append((center[0] + r * math.cos(angle), center[1] + r * math.sin(angle)))

    line((left + r, top), (right - r, top))
    arc((right - r, top + r), -math.pi / 2)
    line((right, top + r), (right, bottom - r))
    arc((right - r, bottom - r), 0)
    line((right - r, bottom), (left + r, bottom))
    arc((left + r, bottom - r), math.pi / 2)
    line((left, bottom - r), (left, top + r))
    arc((left + r, top + r), math.pi)
    return points


def stadium_points(rect: pygame.Rect) -> list[tuple[float, float]]:
    """Points about a pixel apart around a rectangle whose short sides are half circles."""
    return rounded_points(rect, min(rect.width, rect.height) / 2)


def circle_points(center, radius: float) -> list[tuple[float, float]]:
    """Points about a pixel apart around a circle, clockwise from the top."""
    count = max(8, round(2 * math.pi * radius))
    return [(center[0] + radius * math.sin(2 * math.pi * i / count), center[1] - radius * math.cos(2 * math.pi * i / count)) for i in range(count)]


def dashed_line(surface: pygame.Surface, color, points: Sequence[tuple[float, float]], width: int = 1, dash: int = 4, gap: int = 3) -> None:
    """A dashed line width wide through points about a pixel apart, such as
    rounded_points gives: dash points drawn, then gap left out, and so on."""
    period = dash + gap
    run: list[tuple[float, float]] = []
    for index, point in enumerate(points):
        if index % period < dash:
            run.append(point)
        elif run:
            if len(run) > 1:
                pygame.draw.lines(surface, color, False, run, width)
            run = []
    if len(run) > 1:
        pygame.draw.lines(surface, color, False, run, width)


def dashed_rect(surface: pygame.Surface, color, rect: pygame.Rect, radius: float = 0, width: int = 1, dash: int = 4, gap: int = 3) -> None:
    """A dashed outline just inside a rectangle, its corners rounded by radius."""
    dashed_line(surface, color, rounded_points(rect, radius), width, dash, gap)


def dashed_stadium(surface: pygame.Surface, color, rect: pygame.Rect, width: int = 1, dash: int = 4, gap: int = 3) -> None:
    """A dashed outline just inside a rectangle whose short sides are half circles."""
    dashed_line(surface, color, stadium_points(rect), width, dash, gap)


def dashed_circle(surface: pygame.Surface, color, center, radius: float, width: float, dash: float, gap: float, round_ends: bool = False) -> None:
    """A circle drawn as dashes, evenly spaced: radius is the middle of the
    line, dash and gap about how long each dash and the space after it are.
    With round_ends each dash ends in a half circle."""
    count = max(1, round(2 * math.pi * radius / (dash + gap)))
    step = 2 * math.pi / count
    length = step * dash / (dash + gap)
    inner, outer = radius - width / 2, radius + width / 2
    for index in range(count):
        start = index * step
        angles = [start + length * k / 6 for k in range(7)]
        points = [(center[0] + outer * math.cos(a), center[1] + outer * math.sin(a)) for a in angles]
        points += [(center[0] + inner * math.cos(a), center[1] + inner * math.sin(a)) for a in reversed(angles)]
        pygame.draw.polygon(surface, color, points)
        if round_ends:
            for a in (angles[0], angles[-1]):
                pygame.draw.circle(surface, color, (center[0] + radius * math.cos(a), center[1] + radius * math.sin(a)), width / 2)


# Text with code and bold words in it, such as the lessons' explanations.

#: `code` in backticks, **bold** between double stars (with code in it, if
#: you like), and [[a link]] in double square brackets.
_MARKUP = re.compile(r"`([^`]+)`|\*\*(.+?)\*\*|\[\[(.+?)\]\]")


class _Piece(NamedTuple):
    text: str
    font: pygame.font.Font
    x: int
    y: int
    #: The number of the [[link]] it belongs to, or -1.
    link: int


def _styled_runs(string: str, size: int, bold: bool) -> list[tuple[str, pygame.font.Font, int]]:
    """The string in runs of one font each, and the link number of each run."""
    runs = []
    links = 0
    at = 0
    for match in _MARKUP.finditer(string):
        if match.start() > at:
            runs.append((string[at : match.start()], font(size, bold), -1))
        code, strong, link = match.groups()
        if code is not None:
            runs.append((code, font(size - 1, bold, mono=True), -1))
        elif strong is not None:
            # Bold text may have code in it: **`name` works!**
            runs.extend(_styled_runs(strong, size, True))
        else:
            runs.append((link, font(size, True), links))
            links += 1
        at = match.end()
    if at < len(string):
        runs.append((string[at:], font(size, bold), -1))
    return runs


def _rich_layout(string: str, size: int, wrap: int, bold: bool) -> tuple[list[_Piece], int, int]:
    """Where each word of rich_text goes, and how wide and high it all is.
    Words in different fonts with no space between them stay together."""
    base = font(size, bold)
    line_height = base.get_linesize()
    words: list[list[tuple[str, pygame.font.Font, int]]] = [[]]
    gaps: list[int] = [0]
    breaks: set[int] = set()
    for text_run, each, link in _styled_runs(string, size, bold):
        for part in re.split(r"(\s+)", text_run):
            if not part:
                continue
            if part.isspace():
                if words[-1]:
                    words.append([])
                    gaps.append(0)
                gaps[-1] += each.size(" ")[0] * part.count(" ")
                if "\n" in part:
                    breaks.add(len(words) - 1)
            else:
                words[-1].append((part, each, link))
    pieces: list[_Piece] = []
    x = y = width = 0
    for index, word in enumerate(words):
        if not word:
            continue
        word_width = sum(each.size(part)[0] for part, each, _ in word)
        gap = gaps[index] if x > 0 else 0
        if index in breaks or (x > 0 and wrap and x + gap + word_width > wrap):
            x, gap = 0, 0
            y += line_height
        x += gap
        for part, each, link in word:
            if wrap and each.size(part)[0] > wrap:
                # A word wider than a whole line, such as a long file name, gets
                # lines of its own, broken after a / or _ where it can be.
                if x > 0:
                    x = 0
                    y += line_height
                while each.size(part)[0] > wrap and len(part) > 1:
                    fits = next((n for n in range(len(part) - 1, 0, -1) if each.size(part[:n])[0] <= wrap), 1)
                    nice = max(part.rfind("/", 0, fits), part.rfind("_", 0, fits))
                    if nice > 0:
                        fits = nice + 1
                    pieces.append(_Piece(part[:fits], each, 0, y, link))
                    width = max(width, each.size(part[:fits])[0])
                    part = part[fits:]
                    y += line_height
            pieces.append(_Piece(part, each, x, y, link))
            x += each.size(part)[0]
            width = max(width, x)
    return pieces, width, (y + line_height if pieces else 0)


def rich_text(
    surface: pygame.Surface,
    string: str,
    size: int,
    color,
    pos: tuple[int, int],
    wrap: int = 0,
    bold: bool = False,
    link_color=None,
    links: list[tuple[int, pygame.Rect]] | None = None,
) -> pygame.Rect:
    """Draws text in which `code` is in the monospace font, **bold** is bold
    and [[a link]] is bold and underlined, in link_color if given. Lines break
    at wrap. Each link's number (0 for the first) and rect go into links, if
    given. Returns where the text went."""
    pieces, width, height = _rich_layout(string, size, wrap, bold)
    ascent = font(size, bold).get_ascent()
    line_height = font(size, bold).get_linesize()
    under = pos[1] + ascent + 2
    previous: _Piece | None = None
    for piece in pieces:
        ink = link_color if piece.link >= 0 and link_color else color
        image = piece.font.render(piece.text, True, ink)
        left = pos[0] + piece.x
        surface.blit(image, (left, pos[1] + piece.y + ascent - piece.font.get_ascent()))
        if piece.link >= 0:
            # Under the spaces between the words of a link too.
            joined = previous and previous.link == piece.link and previous.y == piece.y
            start = pos[0] + previous.x + previous.font.size(previous.text)[0] if joined else left
            pygame.draw.line(surface, ink, (start, under + piece.y), (left + image.get_width() - 1, under + piece.y))
            if links is not None:
                links.append((piece.link, pygame.Rect(start, pos[1] + piece.y, left + image.get_width() - start, line_height)))
        previous = piece
    return pygame.Rect(pos[0], pos[1], width, height)


def rich_size(string: str, size: int, wrap: int = 0, bold: bool = False) -> tuple[int, int]:
    """How big rich_text draws string."""
    _, width, height = _rich_layout(string, size, wrap, bold)
    return width, height


# Marks drawn as shapes, since not every font has ✓ and ✗.

#: The kinds of mark: check ✓, cross ✗, bang !, again ↻ and close ✕.
MARKS = ("check", "cross", "bang", "again", "close")


def _draw_mark(big: pygame.Surface, kind: str, box: pygame.Rect, color, width: float) -> None:
    def at(x: float, y: float) -> tuple[float, float]:
        return box.x + box.width * x, box.y + box.height * y

    def line(points: list[tuple[float, float]]) -> None:
        dots = [at(*point) for point in points]
        pygame.draw.lines(big, color, False, dots, round(width))
        for dot in dots:
            pygame.draw.circle(big, color, dot, width / 2)

    if kind == "check":
        line([(0.16, 0.54), (0.4, 0.78), (0.86, 0.26)])
    elif kind in ("cross", "close"):
        reach = 0.2 if kind == "cross" else 0.14
        line([(reach, reach), (1 - reach, 1 - reach)])
        line([(1 - reach, reach), (reach, 1 - reach)])
    elif kind == "bang":
        line([(0.5, 0.14), (0.5, 0.58)])
        pygame.draw.circle(big, color, at(0.5, 0.84), width * 0.62)
    elif kind == "again":
        # Most of a circle, clockwise from the top right round to the top
        # left, with the arrow's head there pointing on round.
        center, radius = at(0.5, 0.55), box.width * 0.34
        start, end = math.radians(-50), math.radians(235)
        points = [(center[0] + radius * math.cos(a), center[1] + radius * math.sin(a)) for a in (start + (end - start) * i / 24 for i in range(25))]
        pygame.draw.lines(big, color, False, points, round(width))
        tip = points[-1]
        ahead = (-math.sin(end), math.cos(end))
        out = (math.cos(end), math.sin(end))
        size = width * 1.5
        pygame.draw.polygon(big, color, [
            (tip[0] + ahead[0] * size * 1.1, tip[1] + ahead[1] * size * 1.1),
            (tip[0] - ahead[0] * size * 0.3 + out[0] * size, tip[1] - ahead[1] * size * 0.3 + out[1] * size),
            (tip[0] - ahead[0] * size * 0.3 - out[0] * size, tip[1] - ahead[1] * size * 0.3 - out[1] * size),
        ])


@functools.cache
def mark_image(kind: str, size: int, color, weight: float = 0.13) -> pygame.Surface:
    """A mark (one of MARKS) size pixels square, its lines weight times size thick."""

    def draw(big: pygame.Surface, scale: int) -> None:
        _draw_mark(big, kind, big.get_rect(), color, max(1.0, size * scale * weight))

    return smooth((size, size), draw, background=color)


def mark(surface: pygame.Surface, kind: str, rect: pygame.Rect, color, weight: float = 0.13) -> None:
    """Draws a mark (one of MARKS) into a square rect."""
    surface.blit(mark_image(kind, rect.width, tuple(color), weight), rect)


@functools.cache
def round_mark_image(kind: str, diameter: int, fill, color) -> pygame.Surface:
    def draw(big: pygame.Surface, scale: int) -> None:
        middle = big.get_width() / 2
        pygame.draw.circle(big, fill, (middle, middle), middle)
        inner = big.get_rect().inflate(-big.get_width() * 0.5, -big.get_height() * 0.5)
        _draw_mark(big, kind, inner, color, max(1.0, diameter * scale * 0.11))

    return smooth((diameter, diameter), draw, background=fill)


def round_mark(surface: pygame.Surface, kind: str, center, diameter: int, fill, color=theme.WHITE) -> pygame.Rect:
    """A round badge of fill with a mark (one of MARKS) on it, such as a
    white ✓ on green. Returns where it went."""
    image = round_mark_image(kind, diameter, tuple(fill), tuple(color))
    rect = image.get_rect(center=(round(center[0]), round(center[1])))
    surface.blit(image, rect)
    return rect


@functools.cache
def _shadow_image(size: tuple[int, int], radius: int, blur: int, alpha: int) -> pygame.Surface:
    image = pygame.Surface((size[0] + blur * 2, size[1] + blur * 2), pygame.SRCALPHA)
    for step in range(blur, 0, -2):
        layer = pygame.Surface(image.get_size(), pygame.SRCALPHA)
        rect = pygame.Rect(blur - step, blur - step, size[0] + step * 2, size[1] + step * 2)
        pygame.draw.rect(layer, (0, 0, 0, round(alpha * 2 / blur)), rect, border_radius=radius + step)
        image.blit(layer, (0, 0))
    return image


def shadow(surface: pygame.Surface, rect: pygame.Rect, radius: int, offset: int = 10, blur: int = 24, alpha: int = 70) -> None:
    """A soft shadow under rect, offset pixels further down, fading out over blur pixels."""
    image = _shadow_image(rect.size, radius, blur, alpha)
    surface.blit(image, (rect.x - blur, rect.y - blur + offset))
