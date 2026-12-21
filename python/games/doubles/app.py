"""Doubles on the screen: the ladder, the board, the sliding tiles and the buttons."""

from __future__ import annotations

import math
from types import ModuleType
from typing import NamedTuple

import pygame

from games.doubles import sprites
from games.doubles import state as play
from games.doubles.model import SIZE, TARGET
from games.shared import storage, theme, ui
from games.shared.theme import ease_out_cubic
from games.shared.app import GameApp

BEST_KEY = "doubles.best"
ARROW_KEYS = {pygame.K_LEFT: "left", pygame.K_RIGHT: "right", pygame.K_UP: "up", pygame.K_DOWN: "down"}
#: W A S D by their place on the keyboard, so they work on any layout.
WASD_SCANCODES = {pygame.KSCAN_W: "up", pygame.KSCAN_A: "left", pygame.KSCAN_S: "down", pygame.KSCAN_D: "right"}
WASD_KEYS = {pygame.K_w: "up", pygame.K_a: "left", pygame.K_s: "down", pygame.K_d: "right"}
STEPS = {"left": (-1, 0), "right": (1, 0), "up": (0, -1), "down": (0, 1)}

#: How far the mouse has to move on the board to slide, in pixels.
SWIPE_DISTANCE = 24
#: The board is never wider than this, as on the web page.
MAX_BOARD = 464
LADDER_HEIGHT = 34
#: 2, 4, 8 and so on up to the target.
RUNGS = [2 ** power for power in range(1, TARGET.bit_length())]

# How long things take, in seconds, as on the web page.
SLIDE_SECONDS = 0.11
MERGE_DELAY, MERGE_SECONDS = 0.09, 0.21
ADD_DELAY, ADD_SECONDS = 0.11, 0.17
GONE_SECONDS = 0.32
NUDGE_SECONDS = 0.18
RESULT_DELAY = 0.5

#: The empty squares, a little lighter than the board, with a shadow along the top.
SQUARE = (32, 46, 56)
SQUARE_SHADOW = (16, 26, 34)
WHITE_TILE = (242, 245, 247)

#: The marks on the tiles, drawn in a 24 by 24 box like the web page's.
MARKS = {
    "diamond": [(12, 3.5), (20.5, 12), (12, 20.5), (3.5, 12)],
    "triangle": [(12, 4.5), (20.5, 19), (3.5, 19)],
    "square": [(5.5, 5.5), (18.5, 5.5), (18.5, 18.5), (5.5, 18.5)],
    "plus": [(9.5, 4), (14.5, 4), (14.5, 9.5), (20, 9.5), (20, 14.5), (14.5, 14.5), (14.5, 20), (9.5, 20), (9.5, 14.5), (4, 14.5), (4, 9.5), (9.5, 9.5)],
    "star": [(12, 2.8), (14.8, 8.8), (21.3, 9.5), (16.4, 13.9), (17.8, 20.3), (12, 17), (6.2, 20.3), (7.6, 13.9), (2.7, 9.5), (9.2, 8.8)],
}
#: The number's size for each count of digits, as a share of the board's width.
DIGIT_SIZES = {1: 0.11, 2: 0.095, 3: 0.078, 4: 0.062, 5: 0.048, 6: 0.048}


def mix_with_white(color, amount: float):
    return tuple(round(channel * amount + 255 * (1 - amount)) for channel in color)


class Band(NamedTuple):
    color: tuple
    ink: tuple
    mark: str
    #: How much of the color the lower number of the pair gets, mixed with white.
    lighter: float


#: The numbers come in bands of two, such as 8 and 16. Each band has its own
#: color and mark, and the higher number of the two shows its mark twice, so
#: color is never the only cue.
BANDS = [
    Band(theme.BLUE, theme.BLUE_INK, "circle", 0.62),
    Band(theme.GREEN, theme.GREEN_INK, "diamond", 0.62),
    Band(theme.YELLOW, theme.YELLOW_INK, "triangle", 0.55),
    Band(theme.RED, theme.RED_INK, "square", 0.62),
    Band(theme.PURPLE, theme.PURPLE_INK, "plus", 0.62),
    Band(WHITE_TILE, theme.YELLOW_INK, "star", 1.0),
]


class Face(NamedTuple):
    fill: tuple
    ink: tuple
    mark: str
    marks: int
    #: The white tiles' yellow rim.
    rim: bool


def face_of(value) -> Face:
    try:
        power = round(math.log2(value))
    except (ValueError, OverflowError, TypeError):
        power = 0
    is_power = power >= 1
    band = BANDS[min(len(BANDS) - 1, (power - 1) // 2)] if is_power else BANDS[0]
    marks = 2 if is_power and power % 2 == 0 else 1
    fill = band.color if marks == 2 else mix_with_white(band.color, band.lighter)
    return Face(fill, band.ink, band.mark, marks, band is BANDS[-1])


def load_best() -> int:
    best = storage.load(BEST_KEY, 0)
    return best if isinstance(best, int) and not isinstance(best, bool) and best > 0 else 0


def is_number(value) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool)


def count_tiles(board) -> int:
    return sum(1 for _, row in sprites.rows_of(board) for value in row if sprites.is_tile(value))


def swipe_direction(dx: int, dy: int) -> str | None:
    if max(abs(dx), abs(dy)) < SWIPE_DISTANCE:
        return None
    if abs(dx) > abs(dy):
        return "right" if dx > 0 else "left"
    return "down" if dy > 0 else "up"


def is_key(event: pygame.event.Event, scancode: int, key: int) -> bool:
    """Whether the key at the place of scancode was pressed, or key if the event doesn't say where."""
    place = getattr(event, "scancode", 0)
    return place == scancode if place else event.key == key


def direction_of(event: pygame.event.Event) -> str | None:
    if event.key in ARROW_KEYS:
        return ARROW_KEYS[event.key]
    place = getattr(event, "scancode", 0)
    return WASD_SCANCODES.get(place) if place else WASD_KEYS.get(event.key)


def draw_mark(surface: pygame.Surface, mark: str, color, box: pygame.Rect) -> None:
    scale = box.width / 24
    if mark == "circle":
        pygame.draw.circle(surface, color, box.center, 6.5 * scale)
        return
    points = [(box.x + x * scale, box.y + y * scale) for x, y in MARKS[mark]]
    pygame.draw.polygon(surface, color, points)


def draw_face(surface: pygame.Surface, value, face: pygame.Rect, font_size: int, marks: bool = True) -> None:
    """A tile's number with its color and marks."""
    style = face_of(value)
    radius = round(face.width * 0.18)
    pygame.draw.rect(surface, style.fill, face, border_radius=radius)
    if style.rim:
        pygame.draw.rect(surface, theme.YELLOW, face, width=max(2, round(face.width * 0.035)), border_radius=radius)
    if marks:
        size = round(face.height * 0.17)
        x = face.x + face.width * 0.09
        for _ in range(style.marks):
            draw_mark(surface, style.mark, style.ink, pygame.Rect(round(x), round(face.y + face.height * 0.09), size, size))
            x += size + face.width * 0.04
    ui.text(surface, str(value), max(1, font_size), theme.TEXT, face.center, "center", bold=True)


class ArrowButton(ui.Button):
    """A button with an arrow on it, laid out like the arrow keys."""

    CHEVRON = [(5.5, 15.5), (12, 9), (18.5, 15.5)]
    TURNS = {"up": 0, "right": 90, "down": 180, "left": 270}

    def __init__(self, direction: str, action) -> None:
        super().__init__("", action)
        self.direction = direction

    def width(self) -> int:
        return 48

    def draw(self, surface: pygame.Surface) -> None:
        super().draw(surface)
        color = theme.TEXT if self.enabled else theme.CONTROL_EDGE
        angle = math.radians(self.TURNS[self.direction])
        cx, cy = self.rect.center
        points = []
        for x, y in self.CHEVRON:
            x, y = (x - 12) * 22 / 24, (y - 12) * 22 / 24
            points.append((cx + x * math.cos(angle) - y * math.sin(angle), cy + x * math.sin(angle) + y * math.cos(angle)))
        pygame.draw.lines(surface, color, False, points, 3)
        for point in points:
            pygame.draw.circle(surface, color, point, 1.4)


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state = play.start_game(play.create_board(rules), load_best())
        self.layout = sprites.fresh_layout(self.state.present.board)
        self.shown_turn = self.state.present
        self.shown_round = self.state.round
        #: Where each tile started its slide, in rows and columns.
        self.starts: dict[int, tuple[float, float]] = {}
        #: Seconds since the tiles last changed.
        self.age = 0.0
        #: The way the board nudges after an arrow that changed nothing, and for how long it has.
        self.nudge: tuple[str, float] | None = None
        self.swipe: tuple[int, int] | None = None
        #: Keys held down, so that holding one makes only one move.
        self.held: set[int] = set()
        self.result_for = 0.0
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.panel_rect = pygame.Rect(0, 0, 0, 0)
        self.arrow_buttons = [ArrowButton(direction, lambda direction=direction: self.move(direction)) for direction in ("up", "left", "down", "right")]
        self.undo_button = ui.Button("Undo", self.undo)
        self.new_button = ui.Button("New game", self.new_game)
        self.over_undo_button = ui.Button("Undo", self.undo)
        self.over_new_button = ui.Button("New game", self.new_game, primary=True)
        self.waiting_new_button = ui.Button("New game", self.new_game)
        self.keep_going_button = ui.Button("Keep going", self.keep_going, primary=True)

    # Actions

    def move(self, direction: str) -> None:
        before = self.state
        self.state = play.move(self.rules, self.state, direction)
        if self.state is not before and self.state.blocked is not None and self.state.present is before.present:
            self.nudge = (direction, 0.0)
        if self.state.best != before.best:
            storage.save(BEST_KEY, self.state.best)

    def undo(self) -> None:
        self.state = play.undo(self.rules, self.state)

    def keep_going(self) -> None:
        self.state = play.keep_going(self.state)

    def new_game(self) -> None:
        self.state = play.new_game(self.rules, self.state)

    # What is going on

    def is_over(self) -> bool:
        return play.is_over(self.rules, self.state)

    def is_waiting(self) -> bool:
        return play.is_waiting(self.rules, self.state)

    def highest(self):
        highest = self.rules.highest_tile(self.state.present.board)
        return highest if is_number(highest) else 0

    def result_buttons(self) -> list[ui.Button]:
        if self.result_for <= RESULT_DELAY:
            return []
        if self.is_over():
            return [self.over_undo_button, self.over_new_button] if self.state.previous else [self.over_new_button]
        if self.is_waiting():
            return [self.waiting_new_button, self.keep_going_button]
        return []

    def describe(self) -> str:
        """What just happened, for the line under the board."""
        state = self.state
        present, previous = state.present, state.previous
        if self.is_over():
            return "No moves left."
        if state.blocked is not None:
            return f"Nothing can slide {state.blocked}."
        if state.undone:
            return "You took back the last move."
        if present.direction is None or previous is None:
            return "Slide the tiles with the arrow keys. Equal tiles join up."
        points = present.score - previous.score
        joins = count_tiles(previous.board) - count_tiles(present.board) + (1 if present.added else 0)
        if joins <= 0:
            return f"Slid {present.direction}."
        pairs = "one pair" if joins == 1 else f"{joins} pairs"
        return f"Slid {present.direction}: {pairs} joined, +{points:,}."

    # Input

    def handle_event(self, event: pygame.event.Event) -> None:
        if event.type == pygame.WINDOWFOCUSLOST:
            self.held.clear()
            self.swipe = None
            return
        if any(button.handle(event) for button in self.result_buttons()):
            return
        playing = not self.is_over() and not self.is_waiting()
        for button in self.arrow_buttons:
            button.enabled = playing
        self.undo_button.enabled = self.state.previous is not None
        if any(button.handle(event) for button in [*self.arrow_buttons, self.undo_button, self.new_button]):
            return
        if event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            on_panel = bool(self.result_buttons()) and self.panel_rect.collidepoint(event.pos)
            self.swipe = event.pos if self.board_rect.collidepoint(event.pos) and not on_panel else None
        elif event.type == pygame.MOUSEMOTION and self.swipe is not None:
            direction = swipe_direction(event.pos[0] - self.swipe[0], event.pos[1] - self.swipe[1])
            if direction:
                # One drag is one move, however far it goes.
                self.swipe = None
                self.move(direction)
        elif event.type == pygame.MOUSEBUTTONUP and event.button == 1:
            self.swipe = None
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)
        elif event.type == pygame.KEYUP:
            self.held.discard(event.key)

    def handle_key(self, event: pygame.event.Event) -> None:
        mod = getattr(event, "mod", 0)
        command = mod & (pygame.KMOD_CTRL | pygame.KMOD_META)
        if (is_key(event, pygame.KSCAN_Z, pygame.K_z) and command and not mod & pygame.KMOD_SHIFT) or (
            is_key(event, pygame.KSCAN_U, pygame.K_u) and not mod & (pygame.KMOD_CTRL | pygame.KMOD_META | pygame.KMOD_ALT)
        ):
            self.undo()
        elif mod & (pygame.KMOD_CTRL | pygame.KMOD_META | pygame.KMOD_ALT):
            return
        elif direction := direction_of(event):
            if event.key not in self.held:
                self.held.add(event.key)
                self.move(direction)
        elif event.key in (pygame.K_RETURN, pygame.K_KP_ENTER):
            if self.is_over():
                self.new_game()
            elif self.is_waiting():
                self.keep_going()

    # Animation

    def position(self, sprite: sprites.Sprite) -> tuple[float, float]:
        """Where a tile is drawn now, in rows and columns."""
        start = self.starts.get(sprite.key, (sprite.row, sprite.col))
        t = ease_out_cubic(min(1.0, self.age / SLIDE_SECONDS))
        return (start[0] + (sprite.row - start[0]) * t, start[1] + (sprite.col - start[1]) * t)

    def sync_layout(self) -> None:
        """Follows the tiles to the present turn: a move slides them, anything else just redraws them."""
        state = self.state
        present = state.present
        if state.round != self.shown_round:
            self.layout = sprites.fresh_layout(present.board)
            self.starts = {}
        elif present is not self.shown_turn:
            now = {sprite.key: self.position(sprite) for sprite in self.layout.sprites}
            if state.previous is self.shown_turn and present.direction is not None:
                self.layout = sprites.move_layout(self.layout, present.board, present.direction, present.added)
            else:
                self.layout = sprites.match_layout(self.layout, present.board)
            self.starts = {sprite.key: now[sprite.key] for sprite in self.layout.sprites if sprite.key in now}
        else:
            return
        self.shown_turn = present
        self.shown_round = state.round
        self.age = 0.0

    def update(self, seconds: float) -> None:
        self.sync_layout()
        self.age += seconds
        if self.nudge is not None:
            direction, age = self.nudge
            self.nudge = (direction, age + seconds) if age + seconds < NUDGE_SECONDS else None
        self.result_for = self.result_for + seconds if self.is_over() or self.is_waiting() else 0.0

    def scale_of(self, sprite: sprites.Sprite) -> float:
        """How big a tile is drawn now: new ones pop up, merged ones bounce."""
        if sprite.kind == "merged":
            t = (self.age - MERGE_DELAY) / MERGE_SECONDS
            if t < 0:
                return 0.0
            if t < 0.6:
                return 0.6 + 0.52 * ease_out_cubic(t / 0.6)
            return 1.12 - 0.12 * ease_out_cubic(min(1.0, (t - 0.6) / 0.4))
        if sprite.kind == "added":
            return ease_out_cubic(max(0.0, min(1.0, (self.age - ADD_DELAY) / ADD_SECONDS)))
        if sprite.kind == "gone":
            return 1.0 if self.age < GONE_SECONDS else 0.0
        return 1.0

    def nudge_offset(self, width: int) -> tuple[int, int]:
        if self.nudge is None:
            return (0, 0)
        direction, age = self.nudge
        amount = math.sin(math.pi * ease_out_cubic(min(1.0, age / NUDGE_SECONDS))) * 0.015 * width
        dx, dy = STEPS[direction]
        return (round(dx * amount), round(dy * amount))

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        self.sync_layout()
        state = self.state
        top = rect.y + 66
        ladder_top = top + 6
        board_top = ladder_top + LADDER_HEIGHT + 14 + 10
        side = min(rect.width - 20, rect.bottom - board_top - 10 - 48 - 88, MAX_BOARD)
        side = max(120, side - side % SIZE)
        board = pygame.Rect(0, 0, side, side)
        board.midtop = (rect.centerx, board_top)
        self.board_rect = board
        column = pygame.Rect(board.x - 10, rect.y, side + 20, rect.height)

        stats = [("Score", f"{state.present.score:,}"), ("Best", f"{state.best:,}")]
        ui.header(surface, column, "Doubles", stats)
        self.draw_ladder(surface, pygame.Rect(column.x, ladder_top, column.width, LADDER_HEIGHT), self.highest())
        ui.board_frame(surface, board)
        self.draw_board(surface, board.move(self.nudge_offset(side)))

        ui.text(surface, self.describe(), 16, theme.MUTED, (column.x, board.bottom + 22))
        controls_y = board.bottom + 10 + 48
        playing = not self.is_over() and not self.is_waiting()
        up, left, down, right = self.arrow_buttons
        up.rect = pygame.Rect(column.x + 52, controls_y, 48, 40)
        left.rect = pygame.Rect(column.x, controls_y + 44, 48, 40)
        down.rect = pygame.Rect(column.x + 52, controls_y + 44, 48, 40)
        right.rect = pygame.Rect(column.x + 104, controls_y + 44, 48, 40)
        for button in self.arrow_buttons:
            button.enabled = playing
            button.draw(surface)
        self.undo_button.enabled = state.previous is not None
        self.undo_button.rect = pygame.Rect(column.right - 128, controls_y, 128, 40)
        self.new_button.rect = pygame.Rect(column.right - 128, controls_y + 48, 128, 40)
        self.undo_button.draw(surface)
        self.new_button.draw(surface)

        buttons = self.result_buttons()
        if buttons and self.is_over():
            highest = self.highest()
            line = f"You made {highest:,}!" if play.made_target(self.rules, state) else f"Highest tile: {highest:,}"
            badge = "New best" if play.is_record(state) else None
            self.panel_rect = ui.result_panel(surface, board, "No moves left", [line], f"{state.present.score:,}", badge, buttons=buttons)
        elif buttons:
            line = f"Keep going for {TARGET * 2:,}, or start over."
            self.panel_rect = ui.result_panel(surface, board, f"You made {TARGET:,}!", [line], f"{state.present.score:,}", None, buttons=buttons)

    def draw_board(self, surface: pygame.Surface, board: pygame.Rect) -> None:
        side = board.width
        cell = side / SIZE
        pad = side * 0.015
        clip = surface.get_clip()
        surface.set_clip(board.clip(clip))
        shadow = max(2, round(side * 0.007))
        for row in range(SIZE):
            for col in range(SIZE):
                slot = pygame.Rect(round(board.x + col * cell + pad), round(board.y + row * cell + pad), round(cell - 2 * pad), round(cell - 2 * pad))
                radius = round(slot.width * 0.18)
                pygame.draw.rect(surface, SQUARE_SHADOW, slot, border_radius=radius)
                pygame.draw.rect(surface, SQUARE, slot.inflate(0, -shadow).move(0, shadow // 2 + shadow % 2), border_radius=radius)
        # Tiles that met slide under the one they made; the new one comes out on top.
        order = {"gone": 0, "merged": 2}
        for sprite in sorted(self.layout.sprites, key=lambda sprite: order.get(sprite.kind, 1)):
            scale = self.scale_of(sprite)
            if scale <= 0:
                continue
            row, col = self.position(sprite)
            size = (cell - 2 * pad) * scale
            center = (board.x + (col + 0.5) * cell, board.y + (row + 0.5) * cell)
            face = pygame.Rect(0, 0, round(size), round(size))
            face.center = (round(center[0]), round(center[1]))
            digits = min(len(str(sprite.value)), 6)
            draw_face(surface, sprite.value, face, round(DIGIT_SIZES.get(digits, 0.048) * side * scale))
        surface.set_clip(clip)

    def draw_ladder(self, surface: pygame.Surface, rect: pygame.Rect, highest) -> None:
        """The way from 2 to the target, lit up as far as the highest tile."""
        rungs = [*RUNGS, highest] if highest > TARGET else RUNGS
        gap = 6
        width = (rect.width - gap * (len(rungs) - 1)) / len(rungs)
        size = min(14, max(9, round(rect.width * 0.032)))
        widest = max((str(value) for value in rungs), key=len)
        while size > 8 and ui.text_size(widest, size, bold=True)[0] > width - 4:
            size -= 1
        for index, value in enumerate(rungs):
            box = pygame.Rect(round(rect.x + index * (width + gap)), rect.y, round(width), rect.height)
            if value == highest:
                pygame.draw.rect(surface, theme.TEXT, box.inflate(8, 8), width=2, border_radius=12)
            if value <= highest:
                draw_face(surface, value, box, size, marks=False)
                continue
            is_target = value == TARGET
            pygame.draw.rect(surface, theme.ACCENT if is_target else theme.CONTROL_EDGE, box, width=2, border_radius=8)
            ui.text(surface, str(value), size, theme.ACCENT if is_target else theme.MUTED, box.center, "center", bold=True)
