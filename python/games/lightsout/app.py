"""Lights Out on the screen: the board, the numbers, the buttons and the hint."""

from __future__ import annotations

import functools
import math
from types import ModuleType

import pygame

from games.lightsout import state as play
from games.lightsout.model import DEFAULT_SIZE, SIZES, Cell, Hint
from games.shared import storage, theme, ui
from games.shared.theme import mix
from games.shared.app import GameApp

ARROWS = {pygame.K_LEFT: (-1, 0), pygame.K_RIGHT: (1, 0), pygame.K_UP: (0, -1), pygame.K_DOWN: (0, 1)}
BEST_KEY = "lightsout.best"
#: How long a light takes to fade on or off.
FADE_SECONDS = 0.18
#: Space around each light inside its square of the board.
GAP = 7

# The lights' own colors, the same as in the web version.
FACE = (29, 47, 61)
FACE_EDGE = (46, 69, 87)
BULB_OFF = (95, 122, 143)
BULB_ON = (255, 251, 234)
GLOW = [(0.0, (255, 247, 214)), (0.38, (249, 212, 97)), (0.62, theme.YELLOW), (1.0, (227, 162, 37))]
HINT_ON_DARK = (125, 180, 255)
HINT_ON_LIT = (13, 63, 134)


def count(amount: int, noun: str, plural: str | None = None) -> str:
    return f"{amount} {noun if amount == 1 else plural or noun + 's'}"


def load_best() -> dict[int, int]:
    """The best results saved earlier, leaving out anything that isn't one."""
    stored = storage.load(BEST_KEY, {})
    best = {}
    if isinstance(stored, dict):
        for size in SIZES:
            presses = stored.get(str(size))
            if isinstance(presses, int) and not isinstance(presses, bool) and presses > 0:
                best[size] = presses
    return best


def save_best(best: dict[int, int]) -> None:
    storage.save(BEST_KEY, {str(size): presses for size, presses in best.items()})


def gradient(t: float):
    """The color of a lit light at t, from its middle (0) to its farthest corner (1)."""
    for (start, low), (end, high) in zip(GLOW, GLOW[1:]):
        if t <= end:
            return mix(low, high, (t - start) / (end - start))
    return GLOW[-1][1]


def radius_of(size: int) -> int:
    return round(size * 0.18)


@functools.cache
def lit_face(size: int) -> pygame.Surface:
    """A light that is on: a rounded square that glows from just above its middle."""
    face = pygame.Surface((size, size), pygame.SRCALPHA)
    cx, cy = size / 2, size * 0.42
    far = math.hypot(cx, size - cy)
    steps = max(16, size)
    for index in range(steps, 0, -1):
        t = index / steps
        pygame.draw.circle(face, gradient(t), (cx, cy), far * t + 1)
    # A darker edge along the bottom.
    shade = pygame.Surface((size, size), pygame.SRCALPHA)
    pygame.draw.rect(shade, (168, 116, 0, 77), shade.get_rect(), border_radius=radius_of(size))
    pygame.draw.rect(shade, (0, 0, 0, 0), shade.get_rect().move(0, -3), border_radius=radius_of(size))
    face.blit(shade, (0, 0))
    mask = pygame.Surface((size, size), pygame.SRCALPHA)
    pygame.draw.rect(mask, (255, 255, 255, 255), mask.get_rect(), border_radius=radius_of(size))
    face.blit(mask, (0, 0), special_flags=pygame.BLEND_RGBA_MIN)
    return face


@functools.cache
def halo(size: int, blur: int) -> pygame.Surface:
    """The yellow glow around a light that is on, blur pixels wide."""
    total = size + blur * 2
    surface = pygame.Surface((total, total), pygame.SRCALPHA)
    for step in range(blur, 0, -1):
        alpha = round(140 * (1 - step / blur) ** 2)
        rect = pygame.Rect(blur - step, blur - step, size + step * 2, size + step * 2)
        pygame.draw.rect(surface, (*theme.YELLOW, alpha), rect, border_radius=radius_of(size) + step)
    return surface


@functools.cache
def target_ring(size: int) -> pygame.Surface:
    """The white ring on the lights a press would switch."""
    surface = pygame.Surface((size, size), pygame.SRCALPHA)
    pygame.draw.rect(surface, (255, 255, 255, 217), surface.get_rect(), width=3, border_radius=radius_of(size))
    return surface


@functools.cache
def bulb_on(size: int) -> pygame.Surface:
    """The bulb of a light that is on: a filled disc with a soft white glow."""
    radius = size * 5.5 / 24
    total = round(radius * 2 + 10)
    surface = pygame.Surface((total, total), pygame.SRCALPHA)
    middle = (total / 2, total / 2)
    for extra, alpha in [(4, 40), (2.5, 80), (1.2, 140)]:
        pygame.draw.circle(surface, (255, 255, 255, alpha), middle, radius + extra)
    pygame.draw.aacircle(surface, BULB_ON, middle, radius)
    return surface


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state = play.start_game(DEFAULT_SIZE, play.create_puzzle(rules, DEFAULT_SIZE), load_best())
        #: The cell the mouse or the keyboard points at.
        self.cursor: Cell | None = None
        self.keyboard = False
        #: How brightly each light shines, from 0 to 1: lights fade on and off.
        self.glow: dict[Cell, float] = {}
        self.over_for = 0.0
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.size_buttons = [self.size_button(size) for size in SIZES]
        self.hint_button = ui.Button("Hint", self.hint)
        self.restart_button = ui.Button("Restart", self.restart)
        self.new_button = ui.Button("New game", self.new_game)
        self.result_button = ui.Button("New game", self.new_game, primary=True)

    # Actions

    def size_button(self, size: int) -> ui.Button:
        return ui.Button(f"{size} × {size}", lambda: self.new_game(size))

    def new_game(self, size: int | None = None) -> None:
        self.state = play.new_game(self.rules, self.state, size or self.state.size)

    def hint(self) -> None:
        self.state = play.show_hint(self.rules, self.state)

    def restart(self) -> None:
        self.state = play.restart(self.state)

    def press(self, cell: Cell) -> None:
        before = self.state.best
        self.state = play.press_light(self.rules, self.state, cell)
        if self.state.best != before:
            save_best(self.state.best)

    # What the cursor points at

    @property
    def board(self):
        return self.state.board

    @property
    def lines(self) -> int:
        """How many rows, and columns, the board has."""
        return max(1, len(self.board))

    def clamp(self, cell: Cell) -> Cell:
        last = self.lines - 1
        return Cell(max(0, min(cell.col, last)), max(0, min(cell.row, last)))

    def middle(self) -> Cell:
        return Cell(self.lines // 2, self.lines // 2)

    def cursor_cell(self) -> Cell | None:
        """Where the cursor is. A new game can be smaller, so the keyboard's stays on the board."""
        if self.cursor is None:
            return None
        if self.keyboard:
            return self.clamp(self.cursor)
        return self.cursor if play.is_on_board(self.board, self.cursor) else None

    def is_over(self) -> bool:
        return self.rules.is_solved(self.board)

    def active_cell(self) -> Cell | None:
        return None if self.is_over() else self.cursor_cell()

    def cell_at(self, pos: tuple[int, int]) -> Cell | None:
        rect = self.board_rect
        if not rect.collidepoint(pos):
            return None
        size = rect.width / self.lines
        return self.clamp(Cell(int((pos[0] - rect.x) / size), int((pos[1] - rect.y) / size)))

    # Input

    def handle_event(self, event: pygame.event.Event) -> None:
        buttons = [*self.size_buttons, self.hint_button, self.restart_button, self.new_button]
        if self.is_over() and self.over_for > 0.5:
            buttons.append(self.result_button)
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.MOUSEMOTION:
            self.cursor = self.cell_at(event.pos)
            self.keyboard = False
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            cell = self.cell_at(event.pos)
            if cell:
                self.press(cell)
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.key in ARROWS:
            dx, dy = ARROWS[event.key]
            start = self.cursor_cell()
            self.cursor = self.clamp(Cell(start.col + dx, start.row + dy)) if start else self.middle()
            self.keyboard = True
        elif event.key in (pygame.K_RETURN, pygame.K_KP_ENTER, pygame.K_SPACE):
            cell = self.cursor_cell()
            if cell:
                self.press(cell)
            else:
                self.cursor, self.keyboard = self.middle(), True
        elif event.key == pygame.K_h and not self.is_over():
            self.hint()
        elif event.key == pygame.K_r and self.state.presses > 0:
            self.restart()
        elif event.key == pygame.K_n:
            self.new_game()

    # Animation

    def update(self, seconds: float) -> None:
        step = seconds / FADE_SECONDS
        glow = {}
        for row, lights in enumerate(self.board):
            for col in range(len(lights)):
                cell = Cell(col, row)
                target = 1.0 if self.rules.is_lit(self.board, cell) else 0.0
                now = self.glow.get(cell, target)
                glow[cell] = min(target, now + step) if target > now else max(target, now - step)
        self.glow = glow
        self.over_for = self.over_for + seconds if self.is_over() else 0.0

    # Words

    def describe_press(self, cell: Cell) -> str:
        """What pressing cell would do, such as "turns 3 lights off and 2 on"."""
        cells = play.cells_switched_by(self.rules, self.board, cell)
        lit = sum(1 for each in cells if self.rules.is_lit(self.board, each))
        dark = len(cells) - lit
        if lit == 0:
            return f"turns {count(dark, 'light')} on"
        if dark == 0:
            return f"turns {count(lit, 'light')} off"
        return f"turns {count(lit, 'light')} off and {dark} on"

    @staticmethod
    def describe_hint(hint: Hint) -> str:
        if not hint.cells:
            return "The hint found nothing to press."
        lights = "the marked light" if len(hint.cells) == 1 else f"the {len(hint.cells)} marked lights"
        if hint.is_top_row:
            return f"Only the bottom row is lit. Press {lights} in the top row, then ask for another hint."
        order = "" if len(hint.cells) == 1 else ", in any order,"
        return f"Press {lights}{order} to chase every light down to the bottom row."

    def readout(self, active: Cell | None) -> str:
        if self.is_over():
            return "Every light is off."
        if active:
            where = f"Row {active.row + 1}, column {active.col + 1}"
            state = "on" if self.rules.is_lit(self.board, active) else "off"
            mark = ", marked by the hint" if self.state.hint and active in self.state.hint.cells else ""
            return f"{where}: {state}{mark}. A press {self.describe_press(active)}."
        if self.state.hint:
            return self.describe_hint(self.state.hint)
        return "Switch every light off. A press switches a light and its neighbors."

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        best = self.state.best.get(self.state.size)
        stats = [
            ("Presses", str(self.state.presses)),
            ("Best", str(best) if best else "–"),
            ("Lights on", str(self.rules.count_lit(self.board))),
        ]
        # The board is square, and gets the room the header and the controls leave.
        side = max(120, min(560, rect.width - 20, rect.height - 264))
        column = pygame.Rect(0, 0, side + 20, rect.height)
        column.midtop = rect.midtop
        top = ui.header(surface, column, "Lights Out", stats) + 14
        self.board_rect = pygame.Rect(column.x + 10, top + 10, side, side)
        ui.board_frame(surface, self.board_rect)
        frame = self.board_rect.inflate(20, 20)

        over = self.is_over()
        active = self.active_cell()
        targets = play.cells_switched_by(self.rules, self.board, active) if active else []
        marked = set(self.state.hint.cells) if self.state.hint and not over else set()
        cell_size = side / self.lines
        for row, lights in enumerate(self.board):
            for col in range(len(lights)):
                cell = Cell(col, row)
                square = pygame.Rect(round(self.board_rect.x + col * cell_size), round(self.board_rect.y + row * cell_size), 0, 0)
                square.size = (round(self.board_rect.x + (col + 1) * cell_size) - square.x, round(self.board_rect.y + (row + 1) * cell_size) - square.y)
                lit = self.rules.is_lit(self.board, cell)
                self.draw_light(surface, square.inflate(-GAP * 2, -GAP * 2), lit, self.glow.get(cell, 1.0 if lit else 0.0),
                                cell in targets, cell in marked, self.keyboard and cell == active)

        ui.text(surface, self.readout(active), 16, theme.MUTED, (frame.x, frame.bottom + 12), wrap=frame.width)
        controls_y = frame.bottom + 70
        label = ui.text(surface, "Size", 16, theme.MUTED, (frame.x, controls_y + 20), "midleft")
        for button, size in zip(self.size_buttons, SIZES):
            button.selected = size == self.state.size
        ui.layout_row(self.size_buttons, label.right + 12, controls_y, gap=8)
        self.hint_button.enabled = not over
        self.restart_button.enabled = self.state.presses > 0
        ui.layout_row([self.hint_button, self.restart_button, self.new_button], frame.x, controls_y + 52)
        for button in [*self.size_buttons, self.hint_button, self.restart_button, self.new_button]:
            button.draw(surface)

        if over and self.over_for > 0.5:
            badge = "New best" if self.state.is_record else None
            score = count(self.state.presses, "press", "presses")
            ui.result_panel(surface, self.board_rect, "Lights out!", ["Every light is off."], score, badge, self.result_button)

    def draw_light(self, surface, face: pygame.Rect, lit: bool, glow: float, target: bool, marked: bool, focused: bool) -> None:
        size = face.width
        radius = radius_of(size)
        if glow > 0:
            blur = max(8, min(22, size // 4))
            shine = halo(size, blur)
            shine.set_alpha(round(255 * glow))
            surface.blit(shine, (face.x - blur, face.y - blur))
        pygame.draw.rect(surface, FACE, face, border_radius=radius)
        pygame.draw.rect(surface, FACE_EDGE, face, width=1, border_radius=radius)
        if glow > 0:
            light = lit_face(size)
            light.set_alpha(round(255 * glow))
            surface.blit(light, face)
        if target:
            surface.blit(target_ring(size), face)
        if focused:
            pygame.draw.rect(surface, theme.WHITE, face.inflate(10, 10), width=3, border_radius=radius + 5)

        # The bulb: an empty ring when off, a filled, glowing disc when on.
        center = face.center
        bulb_radius = size * 5.5 / 24
        if glow > 0:
            disc = bulb_on(size)
            disc.set_alpha(round(255 * glow))
            surface.blit(disc, disc.get_rect(center=center))
        pygame.draw.aacircle(surface, mix(BULB_OFF, BULB_ON, glow), center, bulb_radius, max(1, round(size * 1.5 / 24)))
        if marked:
            unit = size / 24
            ui.dashed_circle(surface, HINT_ON_LIT if lit else HINT_ON_DARK, center, 9.25 * unit, 2 * unit, 3.6 * unit, 2.2 * unit, round_ends=True)
