"""Five Dice on the screen: the dice, the score sheet, the numbers, the buttons
and the animations. Every rule comes from self.rules, so this runs on a
learner's functions too."""

from __future__ import annotations

import functools
import random
from dataclasses import dataclass
from types import ModuleType
from typing import Callable

import pygame

from games.fivedice import dice as pictures
from games.fivedice import state as play
from games.fivedice.model import BONUS_AT, CATEGORIES, CATEGORY_NAMES, DICE_COUNT, LOWER, ROLLS_PER_TURN, TUMBLE_TIME, TURNS, UPPER, GameState
from games.fivedice.state import is_number
from games.shared import storage, theme, ui
from games.shared.app import GameApp
from games.shared.theme import ease_out, mix

BEST_KEY = "fivedice.best"

#: The widest the game gets, as on the web.
MAX_WIDTH = 704
#: Each die starts to tumble this long after the one on its left, in seconds.
STAGGER = 0.045
#: The dice land this long after a roll: what they make shows up then.
LAND = 0.43
#: How long the tags and the scores take to pop up.
APPEAR = 0.18
#: The row scored last lights up for this long, and its score pops for this long.
FLASH = 0.9
POP = 0.26
#: How long a die takes to stand up or sit down, and to turn yellow.
LIFT = 0.15
#: The result panel waits this long after the last row is scored.
RESULT_WAIT = 0.5
#: The height of a section's title on the sheet, Upper or Lower.
HEADING = 22

PAPER = (251, 252, 253)
PAPER_LINE = (221, 229, 234)
#: Text on the yellow tags.
ON_YELLOW = (74, 50, 0)
#: The numbers under the dice and their boxes: white, faint, on the table.
KEY_TEXT = mix(theme.BOARD, theme.WHITE, 0.4)
KEY_EDGE = mix(theme.BOARD, theme.WHITE, 0.22)
#: The keys in the line under the game.
HINT_KEY = mix(theme.PAGE, theme.MUTED, 0.6)

ARROWS = (pygame.K_UP, pygame.K_DOWN, pygame.K_LEFT, pygame.K_RIGHT)
KEEP_KEYS = {
    **{key: index for index, key in enumerate((pygame.K_1, pygame.K_2, pygame.K_3, pygame.K_4, pygame.K_5))},
    **{key: index for index, key in enumerate((pygame.K_KP1, pygame.K_KP2, pygame.K_KP3, pygame.K_KP4, pygame.K_KP5))},
}


def bezier(x1: float, y1: float, x2: float, y2: float) -> Callable[[float], float]:
    """CSS's cubic-bezier() easing: how far along it looks at x, from 0 to 1."""

    def curve(t: float, a: float, b: float) -> float:
        return 3 * a * (1 - t) ** 2 * t + 3 * b * (1 - t) * t * t + t**3

    def ease(x: float) -> float:
        if x <= 0:
            return 0.0
        if x >= 1:
            return 1.0
        low, high = 0.0, 1.0
        for _ in range(24):
            middle = (low + high) / 2
            if curve(middle, x1, x2) < x:
                low = middle
            else:
                high = middle
        return curve((low + high) / 2, y1, y2)

    return ease


TUMBLE_EASE = bezier(0.25, 0.6, 0.3, 1)

# The tumble, as on the web: each property goes through its keyframes, (time,
# value) with time from 0 to 1, eased from each one to the next.
FADE = [(0.0, 0.0), (0.55, 1.0), (1.0, 1.0)]
#: Up and down, as a part of the die's size.
DROP = [(0.0, -0.55), (0.55, 0.05), (0.78, -0.03), (1.0, 0.0)]
#: Turning, in degrees clockwise, for a die that spins that way.
SPIN = [(0.0, -250.0), (0.55, 14.0), (0.78, -4.0), (1.0, 0.0)]
GROW = [(0.0, 0.7), (0.55, 1.04), (0.78, 1.0), (1.0, 1.0)]
#: The pips show once the die is about to land.
PIPS_AT = 0.4


def keyframes(frames: list[tuple[float, float]], t: float) -> float:
    """The value of an animated property at t, from 0 to 1 (before 0, its first value)."""
    if t <= 0:
        return frames[0][1]
    for (start, value), (end, goal) in zip(frames, frames[1:]):
        if t <= end:
            return value + (goal - value) * TUMBLE_EASE((t - start) / (end - start))
    return frames[-1][1]


def clamp(low: float, value: float, high: float) -> float:
    return max(low, min(value, high))


def points(amount) -> str:
    return "1 point" if amount == 1 else f"{amount} points"


def spaced_text(surface: pygame.Surface, string: str, size: int, color, pos: tuple[float, float], spacing: float, anchor: str = "center") -> int:
    """Bold capitals spacing (in ems) apart, their middle at pos[1] and their
    left or center at pos[0]. Returns the width."""
    font = ui.font(size, bold=True)
    images = [font.render(letter, True, color) for letter in string]
    width = sum(image.get_width() for image in images) + round(spacing * size) * (len(images) - 1)
    x = pos[0] - width / 2 if anchor == "center" else pos[0]
    for image in images:
        surface.blit(image, image.get_rect(midleft=(round(x), round(pos[1]))))
        x += image.get_width() + round(spacing * size)
    return width


def arrow(surface: pygame.Surface, color, center: tuple[float, float], up: bool) -> None:
    """A small arrow for the up or down key."""
    x, y = center
    tip = -1 if up else 1
    pygame.draw.polygon(surface, color, [(x, y + 3.5 * tip), (x - 3.5, y - 2 * tip), (x + 3.5, y - 2 * tip)])


def key_box(surface: pygame.Surface, label: str, size: int, color, left: float, middle: float, padding: float, edge=None) -> int:
    """A key on the keyboard, as the web's kbd: its name in a thin box, of
    color unless edge says otherwise. "up" and "down" draw arrows. Returns the
    right edge."""
    if label in ("up", "down"):
        width = round(size * 1.3)
    else:
        width = ui.text_size(label, size, bold=True)[0] + round(padding * 2) + 2
    height = round(size * 1.45)
    box = pygame.Rect(round(left), round(middle - height / 2), width, height)
    pygame.draw.rect(surface, edge or color, box, width=1, border_radius=4)
    if label in ("up", "down"):
        arrow(surface, color, box.center, label == "up")
    else:
        ui.text(surface, label, size, color, box.center, "center", bold=True)
    return box.right


@functools.cache
def dot_image(color: tuple, filled: bool) -> pygame.Surface:
    """One of the dots on the Roll button: filled for a roll that's left."""

    def draw(big: pygame.Surface, scale: int) -> None:
        center = (5 * scale, 5 * scale)
        if filled:
            pygame.draw.circle(big, color, center, 4 * scale)
        else:
            pygame.draw.circle(big, color, center, 4 * scale, width=round(1.5 * scale))

    return ui.smooth((10, 10), draw, background=color)


@dataclass
class DieLook:
    """How one die moves."""

    #: The roll that threw it, or None while it waits for the turn's first roll.
    thrown: int | None = None
    #: Seconds since it was thrown.
    age: float = 99.0
    #: How far it stands up, as a part of its size.
    lift: float = 0.0
    #: How far it has turned yellow, from 0 to 1: kept dice do.
    kept: float = 0.0


class App(GameApp):
    def __init__(self, rules: ModuleType, random_number: Callable[[], float] = random.random) -> None:
        super().__init__(rules)
        self.random = random_number
        self.state = play.start_game(play.read_best(storage.load(BEST_KEY, None)))
        self.looks = [DieLook() for _ in range(DICE_COUNT)]
        #: Seconds since the last roll, and the roll it was.
        self.roll_age = 99.0
        self.roll_seen = self.state.roll_count
        #: Seconds since a row was scored, and which.
        self.scored_age = 99.0
        self.scored_seen: tuple[str | None, int] = (None, 0)
        self.over_for = 0.0
        #: The row of the sheet that the arrow keys are on.
        self.focus: str | None = None
        #: Keys held down, so that holding one doesn't repeat it.
        self.held: set[int] = set()
        self.mouse = (-1, -1)
        self.narrow = False
        self.font = 16
        self.row_pad = 8
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.die_boxes: list[pygame.Rect] = []
        #: Each die with its label: what a click keeps.
        self.die_rects: list[pygame.Rect] = []
        self.roll_rect = pygame.Rect(0, 0, 0, 0)
        self.made_rect = pygame.Rect(0, 0, 0, 0)
        self.sheet_rect = pygame.Rect(0, 0, 0, 0)
        self.sections: list[pygame.Rect] = []
        self.row_rects: dict[str, pygame.Rect] = {}
        self.bonus_rect = pygame.Rect(0, 0, 0, 0)
        self.total_rect = pygame.Rect(0, 0, 0, 0)
        self.panel_rect: pygame.Rect | None = None
        self.new_button = ui.Button("New game", self.new_game)
        self.result_button = ui.Button("New game", self.new_game, primary=True)

    # Actions

    def change(self, state: GameState) -> None:
        if state.best != self.state.best and is_number(state.best):
            storage.save(BEST_KEY, state.best)
        self.state = state

    def roll(self) -> None:
        self.change(play.roll(self.rules, self.state, self.random))

    def keep(self, index: int) -> None:
        self.change(play.keep(self.state, index))

    def score(self, category: str) -> None:
        self.change(play.score(self.rules, self.state, category))
        self.focus = None

    def new_game(self) -> None:
        self.change(play.new_game(self.state))
        self.focus = None

    # What is going on

    def result_shown(self) -> bool:
        return play.is_over(self.state) and self.over_for > RESULT_WAIT

    def open_rows(self) -> list[str]:
        return [category for category in CATEGORIES if play.can_score(self.state, category)]

    def describe(self) -> str:
        """What is going on, for the line under the table."""
        state = self.state
        if play.is_over(state):
            total = self.rules.total_score(dict(state.sheet))
            record = is_number(total) and total > state.best_before
            return f"Game over with {points(total)}.{' A new best!' if record else ''}"
        if state.rolls == 0:
            scored = "" if state.last is None else f"{CATEGORY_NAMES[state.last]}: {points(state.sheet.get(state.last))}. "
            return f"{scored}Turn {play.turn_number(state.sheet)} of {TURNS}: roll the dice."
        made = play.made_of(self.rules, state.dice)
        rolled = f"Roll {state.rolls} of {ROLLS_PER_TURN}: {' '.join(str(die) for die in state.dice)}"
        rolled += f" ({', '.join(made).lower()})." if made else "."
        if state.rolls < ROLLS_PER_TURN:
            return f"{rolled} Keep dice and roll again, or pick a row."
        return f"{rolled} Pick a row to score."

    # Input

    def handle_event(self, event: pygame.event.Event) -> None:
        if event.type in (pygame.MOUSEMOTION, pygame.MOUSEBUTTONDOWN):
            self.mouse = event.pos
        elif event.type == pygame.WINDOWLEAVE:
            self.mouse = (-1, -1)
        buttons = [self.new_button]
        if self.result_shown():
            buttons.append(self.result_button)
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            self.focus = None
            if not (self.result_shown() and self.panel_rect and self.panel_rect.collidepoint(event.pos)):
                self.click(event.pos)
        elif event.type == pygame.KEYUP:
            self.held.discard(event.key)
        elif event.type == pygame.WINDOWFOCUSLOST:
            self.held.clear()
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def click(self, pos: tuple[int, int]) -> None:
        if self.roll_rect.collidepoint(pos):
            self.roll()
            return
        for index, rect in enumerate(self.die_rects):
            if rect.collidepoint(pos):
                self.keep(index)
                return
        for category, rect in self.row_rects.items():
            if rect.collidepoint(pos):
                self.score(category)
                return

    def handle_key(self, event: pygame.event.Event) -> None:
        """1 to 5 keep dice, Space or R rolls, the arrows go through the open
        rows of the sheet and Enter scores one, or starts a new game once this
        one is over."""
        repeated = event.key in self.held
        self.held.add(event.key)
        if event.mod & (pygame.KMOD_CTRL | pygame.KMOD_ALT | pygame.KMOD_META):
            return
        if event.key in ARROWS:
            self.move_focus(event.key)
        elif repeated:
            return
        elif event.key in KEEP_KEYS:
            self.keep(KEEP_KEYS[event.key])
        elif event.key in (pygame.K_SPACE, pygame.K_r):
            self.roll()
        elif event.key in (pygame.K_RETURN, pygame.K_KP_ENTER):
            if play.is_over(self.state):
                self.new_game()
            elif self.focus is not None and play.can_score(self.state, self.focus):
                self.score(self.focus)

    def move_focus(self, key: int) -> None:
        """Up and down go through the open rows; left and right jump to the other half."""
        rows = self.open_rows()
        if self.focus not in rows:
            self.focus = rows[0] if rows else None
            return
        at = rows.index(self.focus)
        if key == pygame.K_UP:
            self.focus = rows[max(0, at - 1)]
        elif key == pygame.K_DOWN:
            self.focus = rows[min(len(rows) - 1, at + 1)]
        else:
            here, there = (UPPER, LOWER) if self.focus in UPPER else (LOWER, UPPER)
            if (key == pygame.K_RIGHT) != (here is UPPER):
                return
            line = here.index(self.focus)
            choices = [category for category in rows if category in there]
            if choices:
                self.focus = min(choices, key=lambda category: abs(there.index(category) - line))

    # Time

    def update(self, seconds: float) -> None:
        state = self.state
        if state.roll_count != self.roll_seen:
            self.roll_seen, self.roll_age = state.roll_count, 0.0
        else:
            self.roll_age += seconds
        rolled = state.rolls > 0
        can_keep = play.can_keep(state)
        for index, look in enumerate(self.looks):
            thrown = state.rolled_at[index] if rolled and index < len(state.rolled_at) else None
            if thrown != look.thrown:
                look.thrown, look.age = thrown, 0.0
            else:
                look.age += seconds
            kept = rolled and index < len(state.kept) and bool(state.kept[index])
            hovered = can_keep and index < len(self.die_rects) and self.die_rects[index].collidepoint(self.mouse)
            lift = (0.13 if hovered else 0.1) if kept else (0.05 if hovered else 0.0)
            look.lift = theme.approach(look.lift, lift, seconds / LIFT * 0.1)
            look.kept = theme.approach(look.kept, 1.0 if kept else 0.0, seconds / LIFT)
        scored = (state.last, len(state.sheet))
        if scored != self.scored_seen:
            self.scored_seen, self.scored_age = scored, 0.0
        else:
            self.scored_age += seconds
        self.over_for = self.over_for + seconds if play.is_over(state) else 0.0
        if self.focus is not None and not play.can_score(state, self.focus):
            self.focus = None

    # Where things go

    def roll_size(self, narrow: bool) -> tuple[int, int]:
        label = ui.text_size("Roll", 17, bold=True)[0]
        if narrow:
            return max(120, label + 10 + 32 + 40), 44
        key = ui.text_size("Space", 13, bold=True)[0] + 10
        return max(136, label + 10 + 32 + 10 + key + 40), 48

    def place(self, left: float, top: float, width: float) -> int:
        """Works out where everything on the table goes, for a table width wide
        with its top-left corner at left, top. Sizes follow the width, as on
        the web. Returns the table's height."""
        cqi = width / 100
        self.narrow = narrow = width < 512
        pad = clamp(6, 2 * cqi, 12)
        tray_side = clamp(4, 2 * cqi, 16)
        dice_gap = clamp(8, 2.5 * cqi, 20)
        roll_width, roll_height = self.roll_size(narrow)
        inner_left = left + pad + tray_side
        inner_width = width - 2 * pad - 2 * tray_side
        dice_width = inner_width if narrow else inner_width - clamp(16, 5 * cqi, 40) - roll_width
        die = int((dice_width - 4 * dice_gap) / 5)
        y = top + pad + clamp(4, 1.5 * cqi, 12)
        self.die_boxes = [pygame.Rect(round(inner_left + index * (die + dice_gap)), round(y), die, die) for index in range(DICE_COUNT)]
        self.die_rects = [pygame.Rect(box.x, box.y, box.width, die + 6 + 20) for box in self.die_boxes]
        dice_bottom = y + die + 6 + 20
        roll_left = round(inner_left + inner_width - roll_width)
        if narrow:
            row = dice_bottom + 4
            height = max(28, roll_height)
            self.roll_rect = pygame.Rect(roll_left, round(row + (height - roll_height) / 2), roll_width, roll_height)
            self.made_rect = pygame.Rect(round(inner_left), round(row), round(inner_width - roll_width - 8), height)
            tray_bottom = row + height
        else:
            self.roll_rect = pygame.Rect(roll_left, round(y + (die + 26 - roll_height) / 2), roll_width, roll_height)
            self.made_rect = pygame.Rect(round(inner_left), round(dice_bottom + 6), round(inner_width), 28)
            tray_bottom = dice_bottom + 6 + 28

        sheet_top = tray_bottom + clamp(8, 2.5 * cqi, 16)
        pad_y, pad_x, gap = clamp(6, 2 * cqi, 12), clamp(8, 2.5 * cqi, 18), clamp(12, 4 * cqi, 32)
        row_height = round(clamp(30, 5 * cqi, 34))
        self.font = round(clamp(13, 2.5 * cqi, 16))
        self.row_pad = 4 if narrow else 8
        sheet_width = width - 2 * pad
        section_width = (sheet_width - 2 * pad_x - gap) / 2
        sheet_height = round(2 * pad_y + HEADING + 8 * row_height)
        self.sheet_rect = pygame.Rect(round(left + pad), round(sheet_top), round(sheet_width), sheet_height)
        self.sections = []
        self.row_rects = {}
        for half, names in enumerate((UPPER, LOWER)):
            section = pygame.Rect(round(left + pad + pad_x + half * (section_width + gap)), round(sheet_top + pad_y), round(section_width), HEADING + 8 * row_height)
            self.sections.append(section)
            for index, category in enumerate(names):
                self.row_rects[category] = pygame.Rect(section.x, section.y + HEADING + index * row_height, section.width, row_height)
        upper, lower = self.sections
        self.bonus_rect = pygame.Rect(upper.x, upper.y + HEADING + len(UPPER) * row_height, upper.width, row_height)
        self.total_rect = pygame.Rect(lower.x, lower.y + HEADING + len(LOWER) * row_height, lower.width, row_height)
        return round(sheet_top + sheet_height + pad - top)

    def fit(self, rect: pygame.Rect) -> int:
        """The table's width: the web's, or narrower when the window is short."""
        # The header, the frame, two lines for the line under it, and the buttons.
        room = rect.height - 80 - 20 - 58 - 14 - 40
        width = min(MAX_WIDTH, rect.width) - 20
        for _ in range(4):
            height = self.place(0, 0, width)
            if height <= room:
                break
            # Narrower than that, the sheet's names no longer fit: the window has to be taller.
            width = max(min(460, width), int(width * room / height))
        return width

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        state = self.state
        total = self.rules.total_score(dict(state.sheet))
        width = self.fit(rect)
        column = pygame.Rect(0, rect.y, width + 20, rect.height)
        column.centerx = rect.centerx
        stats = [
            ui.Stat("Turn", str(play.turn_number(state.sheet)), suffix=f"/{TURNS}"),
            ui.Stat("Score", str(total)),
            ui.Stat("Best", str(state.best)),
        ]
        top = ui.header(surface, column, "Five Dice", stats) + 14
        height = self.place(column.x + 10, top + 10, width)
        self.board_rect = pygame.Rect(column.x + 10, top + 10, width, height)
        ui.board_frame(surface, self.board_rect)

        self.draw_dice(surface)
        self.draw_roll(surface)
        self.draw_made(surface)
        self.draw_sheet(surface, total)

        readout_y = self.board_rect.bottom + 10 + 10
        readout = ui.text(surface, self.describe(), 16, theme.MUTED, (column.x, readout_y + 3), wrap=column.width)
        # Under the line, which can take two: fit() leaves room for that.
        controls_y = max(readout.bottom + 3, readout_y + 24) + 14
        left = ui.layout_row([self.new_button], column.right, controls_y, align="right")
        self.draw_keys(surface, column.x, controls_y + 20, left - 16)
        self.new_button.draw(surface)

        self.panel_rect = None
        if self.result_shown():
            record = is_number(total) and total > state.best_before
            # Over the empty tray, so the finished sheet stays in view.
            over = pygame.Rect(self.board_rect.x, self.board_rect.y + 11, self.board_rect.width, 186)
            self.panel_rect = ui.result_panel(surface, over, "Game over", ["Your total"], str(total), "New best" if record else None, buttons=[self.result_button])

    def draw_dice(self, surface: pygame.Surface) -> None:
        state = self.state
        rolled = state.rolls > 0
        can_keep = play.can_keep(state)
        for index, box in enumerate(self.die_boxes):
            if index >= len(state.dice):
                continue
            look = self.looks[index]
            kept = rolled and index < len(state.kept) and bool(state.kept[index])
            if not rolled:
                image = pictures.waiting_image(box.width)
                surface.blit(image, image.get_rect(center=box.center))
            else:
                hovered = can_keep and self.die_rects[index].collidepoint(self.mouse)
                yellow = round(look.kept * 6) / 6
                outline = max(yellow, 0.6 if hovered else 0.0)
                t = (look.age - index * STAGGER) / TUMBLE_TIME
                face = pictures.face_key(state.dice[index])
                image = pictures.die_image(box.width, face, mix(pictures.DIE, theme.YELLOW, yellow), outline, t >= PIPS_AT)
                if t < 1:
                    spin = 1 if ((look.thrown or 0) + index) % 2 == 0 else -1
                    image = pygame.transform.rotozoom(image, -spin * keyframes(SPIN, t), keyframes(GROW, t))
                    image.set_alpha(round(255 * keyframes(FADE, t)))
                    drop = keyframes(DROP, t)
                else:
                    drop = -look.lift
                surface.blit(image, image.get_rect(center=(box.centerx, round(box.centery + drop * box.width))))
            middle = box.bottom + 6 + 10
            if kept:
                spaced_text(surface, "KEPT", 12, theme.YELLOW, (box.centerx, middle), 0.06)
            else:
                label_width = ui.text_size(str(index + 1), 12, bold=True)[0] + 12
                key_box(surface, str(index + 1), 12, KEY_TEXT, box.centerx - label_width / 2, middle, 5, edge=KEY_EDGE)

    def draw_roll(self, surface: pygame.Surface) -> None:
        """The Roll button, with a dot for each roll left and its key."""
        enabled = play.can_roll(self.state)
        rect = self.roll_rect
        fill = theme.ACCENT if enabled else mix(theme.BOARD, theme.ACCENT, 0.35)
        ink = theme.ON_ACCENT if enabled else mix(theme.BOARD, theme.ON_ACCENT, 0.35)
        pygame.draw.rect(surface, fill, rect, border_radius=10)
        left_over = ROLLS_PER_TURN - self.state.rolls if enabled else 0
        label = ui.text_size("Roll", 17, bold=True)[0]
        key = 0 if self.narrow else ui.text_size("Space", 13, bold=True)[0] + 10
        width = label + 10 + 32 + (10 + key if key else 0)
        x = rect.centerx - width / 2
        ui.text(surface, "Roll", 17, ink, (round(x), rect.centery), "midleft", bold=True)
        x += label + 10
        for index in range(ROLLS_PER_TURN):
            dot = dot_image(ink, index < left_over)
            surface.blit(dot, dot.get_rect(center=(round(x + 4 + index * 12), rect.centery)))
        if key:
            key_box(surface, "Space", 13, mix(fill, ink, 0.6), x + 32 + 10, rect.centery, 4)

    def draw_made(self, surface: pygame.Surface) -> None:
        """The combinations the dice make, as yellow tags under them."""
        if self.state.rolls == 0:
            return
        size = 11 if self.narrow else 13
        padding = (7 if self.narrow else 10) / size
        t = (self.roll_age - LAND) / APPEAR
        x, middle = self.made_rect.x, self.made_rect.centery
        names = play.made_of(self.rules, self.state.dice)
        lines = [[]]
        width = 0
        for name in names:
            each = ui.pill_width(name, size, padding)
            if lines[-1] and width + each > self.made_rect.width:
                lines.append([])
                width = 0
            lines[-1].append((name, each))
            width += each + 6
        height = ui.text_size("Ag", size, bold=True)[1] + 4
        top = middle - (len(lines) * height + (len(lines) - 1) * 4) / 2
        for line in lines:
            x = self.made_rect.x
            for name, each in line:
                layer = pygame.Surface((each, height), pygame.SRCALPHA)
                ui.pill(layer, name, size, ON_YELLOW, theme.YELLOW, 0, height / 2, padding)
                ui.popped(surface, layer, layer.get_rect(topleft=(x, round(top))), t)
                x += each + 6
            top += height + 4

    def draw_sheet(self, surface: pygame.Surface, total) -> None:
        """The score sheet, a card on the table with a column for each half."""
        state = self.state
        pygame.draw.rect(surface, PAPER, self.sheet_rect, border_radius=10)
        for section, title in zip(self.sections, ("UPPER", "LOWER")):
            spaced_text(surface, title, 12, theme.MUTED, (section.x + self.row_pad, section.y + 9), 0.08, anchor="left")
        for category, rect in self.row_rects.items():
            self.draw_row(surface, category, rect)

        font = self.font
        rect = self.bonus_rect
        pygame.draw.rect(surface, PAPER_LINE, (rect.x, rect.y, rect.width, 2))
        name = ui.text(surface, "Bonus", font, theme.TEXT, (rect.x + self.row_pad, rect.centery), "midleft")
        progress = f"{play.upper_sum(state.sheet)} of {BONUS_AT}"
        ui.text(surface, progress, round(font * 0.8125), theme.MUTED, (name.right + font // 2, rect.centery + 1), "midleft")
        bonus = self.rules.upper_bonus(dict(state.sheet))
        shown = str(bonus) if (is_number(bonus) and bonus > 0) or play.is_upper_done(state.sheet) else "–"
        ui.text(surface, shown, font, theme.TEXT, (rect.right - self.row_pad, rect.centery), "midright", bold=True)

        rect = self.total_rect
        pygame.draw.rect(surface, PAPER_LINE, (rect.x, rect.y, rect.width, 2))
        ui.text(surface, "Total", font, theme.TEXT, (rect.x + self.row_pad, rect.centery), "midleft", bold=True)
        ui.text(surface, str(total), round(font * 1.125), theme.TEXT, (rect.right - self.row_pad, rect.centery), "midright", bold=True)

    def draw_row(self, surface: pygame.Surface, category: str, rect: pygame.Rect) -> None:
        """One row of the sheet: its name, and what it scored or would score."""
        state = self.state
        font = self.font
        scored = category in state.sheet
        is_open = not scored and state.rolls > 0
        hovered = is_open and rect.collidepoint(self.mouse) and not self.result_shown()
        is_last = scored and category == state.last
        if is_last and self.scored_age < FLASH:
            pygame.draw.rect(surface, mix(PAPER, theme.YELLOW, 0.6 * (1 - ease_out(self.scored_age / FLASH))), rect)
        elif hovered:
            pygame.draw.rect(surface, mix(PAPER, theme.ACCENT, 0.12), rect)
        pygame.draw.line(surface, PAPER_LINE, rect.topleft, (rect.right - 1, rect.top))

        x = rect.x + self.row_pad
        if category in UPPER:
            size = round(font * 1.125)
            image = pictures.mini_die(size, UPPER.index(category) + 1, theme.TEXT, PAPER)
            surface.blit(image, image.get_rect(midleft=(x - 1, rect.centery)))
            x += size + font // 2
        ui.text(surface, CATEGORY_NAMES[category], font, theme.TEXT, (x, rect.centery), "midleft")

        right = rect.right - self.row_pad
        if scored:
            text = str(state.sheet[category])
            image = ui.font(font, bold=True).render(text, True, theme.TEXT)
            place = image.get_rect(midright=(right, rect.centery))
            if is_last and self.scored_age < POP:
                # It pops in from bigger, around the middle of its column.
                box = pygame.Rect(0, 0, max(round(font * 2.25), image.get_width()), image.get_height())
                box.midright = place.midright
                grow = 1.5 - 0.5 * ease_out(self.scored_age / POP)
                image = pygame.transform.smoothscale(image, (round(image.get_width() * grow), round(image.get_height() * grow)))
                place = image.get_rect(center=(box.centerx + (place.centerx - box.centerx) * grow, box.centery))
            surface.blit(image, place)
        elif is_open:
            preview = self.rules.score_for(category, list(state.dice))
            self.draw_preview(surface, str(preview), preview == 0, right, rect.centery)
        if is_open and self.focus == category:
            pygame.draw.rect(surface, theme.ACCENT, rect.inflate(2, 2), width=3, border_radius=6)

    def draw_preview(self, surface: pygame.Surface, text: str, zero: bool, right: int, middle: int) -> None:
        """What a row would score: in a dashed box, so it never looks written down."""
        font = self.font
        width, height = ui.text_size(text, font, bold=not zero)
        box = pygame.Rect(0, 0, max(round(font * 2.25), width + round(font * 0.75) + 4), round(font * 1.15) + 4)
        layer = pygame.Surface(box.size, pygame.SRCALPHA)
        edge, color = (PAPER_LINE, theme.MUTED) if zero else (theme.ACCENT, theme.ACCENT)
        ui.dashed_rect(layer, edge, layer.get_rect(), radius=6, width=2, dash=4, gap=3)
        ui.text(layer, text, font, color, (box.width // 2, box.height // 2), "center", bold=not zero)
        box.midright = (right, middle)
        ui.popped(surface, layer, box, (self.roll_age - LAND) / APPEAR)

    def draw_keys(self, surface: pygame.Surface, x: int, middle: int, right: int) -> None:
        """The keys to play with, in a line under the table, if it fits before right."""
        parts = [("key", "1"), ("text", "–"), ("key", "5"), ("text", " keep a die · "), ("key", "Space"), ("text", " or "), ("key", "R"),
                 ("text", " roll · "), ("key", "up"), ("text", " "), ("key", "down"), ("text", " and "), ("key", "Enter"), ("text", " score a row")]
        line = pygame.Surface((max(1, right - x), 30), pygame.SRCALPHA)
        end = 0
        for kind, label in parts:
            if kind == "key":
                end = key_box(line, label, 11, HINT_KEY, end, 15, 3)
            else:
                end = ui.text(line, label, 14, theme.MUTED, (end, 15), "midleft").right
        if end <= line.get_width():
            surface.blit(line, (x, middle - 15))
