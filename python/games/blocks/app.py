"""Falling Blocks on the screen: the well, the numbers, the next piece, the
buttons, and the keyboard. Every rule comes from self.rules, so this runs on a
learner's functions too."""

from __future__ import annotations

import random
from types import ModuleType

import pygame

from games.blocks import pictures
from games.blocks import state as play
from games.blocks.model import CLEAR_SECONDS, COLS, ROWS, GameState
from games.shared import storage, theme, ui
from games.shared.app import GameApp

BEST_KEY = "blocks.best"

#: By the key's place on the keyboard, like the other games here.
ARROWS = {pygame.K_LEFT: "left", pygame.K_RIGHT: "right", pygame.K_DOWN: "down", pygame.K_UP: "rotate", pygame.K_SPACE: "drop"}

#: Held down, only these repeat: not turns or drops.
REPEATS = ("left", "right", "down")

#: How long a button of the pad has to be held before it repeats, and how often then.
FIRST_REPEAT_SECONDS = 0.22
REPEAT_SECONDS = 0.07

#: The pad's buttons, left to right.
PAD = ["left", "rotate", "right", "down", "drop"]
PAD_LABELS = {"left": "Left", "rotate": "Rotate", "right": "Right", "down": "Down", "drop": "Drop"}

#: What the keys do, as listed beside the well. Arrows are drawn, not written.
KEYS = [(["left", "right"], "Move"), (["up", "X"], "Rotate"), (["down"], "Faster"), (["Space"], "Drop"), (["P"], "Pause")]
ARROW_NAMES = ("left", "right", "up", "down")

#: Sizes, in pixels: the frame around the well, the columns beside it, and
#: the cells of the well and of the next piece.
FRAME = 10
LEFT_WIDTH, LEFT_GAP = 144, 32
SIDE_WIDTH, SIDE_GAP = 128, 14
PAD_WIDTH, PAD_HEIGHT, PAD_GAP = 56, 48, 6
NEXT_CELL = 18
MIN_CELL, MAX_CELL = 12, 30
#: From the bottom of the frame: the line about the game, then the pad.
BELOW_WELL = 24 + 24 + 14 + PAD_HEIGHT

TITLE = "Falling Blocks"

#: How long the blocks take to fade when the game ends, and when the panel comes.
FADE_SECONDS = 0.4
RESULT_DELAY = 0.5


def load_best() -> int:
    best = storage.load(BEST_KEY, 0)
    return best if isinstance(best, int) and not isinstance(best, bool) and best > 0 else 0


def plural(count: int, noun: str) -> str:
    return f"{count} {noun}{'' if count == 1 else 's'}"


def is_cell(cell) -> bool:
    return isinstance(cell, tuple) and len(cell) == 2 and all(isinstance(n, int) and not isinstance(n, bool) for n in cell)


def is_in_well(cell) -> bool:
    return is_cell(cell) and 0 <= cell[0] < COLS and 0 <= cell[1] < ROWS


def stats_width(stats: list[tuple[str, str]]) -> int:
    """How wide the numbers are side by side, as ui.header sets them."""
    widths = [max(56, ui.text_size(value, 24, bold=True)[0], ui.text_size(label, 14)[0]) for label, value in stats]
    return sum(widths) + 24 * (len(stats) - 1)


def is_one_line(width: int, stats: list[tuple[str, str]]) -> bool:
    """Whether the title and the numbers fit side by side in width."""
    return ui.text_size(TITLE, 30, bold=True)[0] + 24 + stats_width(stats) <= width


def draw_top(surface: pygame.Surface, rect: pygame.Rect, stats: list[tuple[str, str]]) -> int:
    """The title and the numbers above the well, for windows too narrow to have
    them beside it. The numbers go under the title if they don't fit beside it,
    like the web version's. Returns the bottom."""
    if is_one_line(rect.width, stats):
        return ui.header(surface, rect, TITLE, stats)
    ui.text(surface, TITLE, 30, theme.TEXT, (rect.x, rect.y + 8), bold=True)
    x, y = rect.x, rect.y + 56
    for label, value in stats:
        ui.text(surface, label, 14, theme.MUTED, (x, y))
        ui.text(surface, value, 24, theme.TEXT, (x, y + 18), bold=True)
        x += max(56, ui.text_size(value, 24, bold=True)[0], ui.text_size(label, 14)[0]) + 18
    return rect.y + 112


def cubic_bezier(x1: float, y1: float, x2: float, y2: float, progress: float) -> float:
    """CSS timing functions such as ease-in, for the clearing animation."""
    if progress <= 0:
        return 0.0
    if progress >= 1:
        return 1.0
    low, high = 0.0, 1.0
    for _ in range(24):
        t = (low + high) / 2
        x = 3 * (1 - t) ** 2 * t * x1 + 3 * (1 - t) * t * t * x2 + t ** 3
        low, high = (t, high) if x < progress else (low, t)
    t = (low + high) / 2
    return 3 * (1 - t) ** 2 * t * y1 + 3 * (1 - t) * t * t * y2 + t ** 3


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state: GameState = play.start_game(rules, load_best())
        self.saved_best = self.state.best
        self.over_for = 0.0
        #: Keys held down, so a repeat can be told from a new press.
        self.held: set[int] = set()
        #: The pad button held down, and the seconds until it repeats.
        self.pad_pressed: str | None = None
        self.pad_timer = 0.0
        self.frame_rect = pygame.Rect(0, 0, 0, 0)
        self.well_rect = pygame.Rect(0, 0, 0, 0)
        self.pad_rects: dict[str, pygame.Rect] = {}
        self.pause_button = ui.Button("Start", self.toggle_pause)
        self.new_button = ui.Button("New game", self.new_game)
        self.result_button = ui.Button("New game", self.new_game, primary=True)
        self.resume_button = ui.Button("Resume", self.toggle_pause, primary=True)

    # Actions

    def new_game(self) -> None:
        self.state = play.new_game(self.rules, self.state, random.random)
        self.over_for = 0.0

    def toggle_pause(self) -> None:
        self.state = play.toggle_pause(self.state)

    def act(self, action: str) -> None:
        if action == "left":
            self.state = play.move(self.rules, self.state, -1)
        elif action == "right":
            self.state = play.move(self.rules, self.state, 1)
        elif action == "rotate":
            self.state = play.turn(self.rules, self.state)
        elif action == "down":
            self.state = play.soft_drop(self.rules, self.state, random.random)
        elif action == "drop":
            self.state = play.hard_drop(self.rules, self.state, random.random)

    def tap(self) -> None:
        """A click on the well starts the game, or goes on after a pause."""
        if self.state.status in ("ready", "paused"):
            self.toggle_pause()

    def showing_result(self) -> bool:
        return self.state.status == "over" and self.over_for >= RESULT_DELAY

    # Input

    def handle_event(self, event: pygame.event.Event) -> None:
        buttons = [self.pause_button, self.new_button]
        if self.showing_result():
            buttons.append(self.result_button)
        if self.state.status == "paused":
            buttons.append(self.resume_button)
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.KEYDOWN:
            self.handle_key(event)
        elif event.type == pygame.KEYUP:
            self.held.discard(self.key_id(event))
        elif event.type in (pygame.WINDOWFOCUSLOST, pygame.WINDOWMINIMIZED):
            # Leaving the window pauses the game, so pieces don't pile up unseen.
            self.state = play.pause(self.state)
            self.held.clear()
            self.pad_pressed = None
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            pressed = next((action for action, rect in self.pad_rects.items() if rect.collidepoint(event.pos)), None)
            if pressed:
                self.press_pad(pressed)
            elif self.frame_rect.collidepoint(event.pos):
                self.tap()
        elif event.type == pygame.MOUSEBUTTONUP and event.button == 1:
            self.pad_pressed = None
        elif event.type == pygame.MOUSEMOTION and self.pad_pressed:
            if not self.pad_rects[self.pad_pressed].collidepoint(event.pos):
                self.pad_pressed = None

    @staticmethod
    def key_id(event: pygame.event.Event) -> int:
        scancode = getattr(event, "scancode", 0)
        return scancode if scancode else event.key

    def handle_key(self, event: pygame.event.Event) -> None:
        key_id = self.key_id(event)
        repeat = key_id in self.held
        self.held.add(key_id)
        if event.mod & (pygame.KMOD_CTRL | pygame.KMOD_ALT | pygame.KMOD_META):
            return
        scancode = getattr(event, "scancode", 0)
        if scancode:
            is_x, is_p = scancode == pygame.KSCAN_X, scancode == pygame.KSCAN_P
        else:
            is_x, is_p = event.key == pygame.K_x, event.key == pygame.K_p
        action = ARROWS.get(event.key) or ("rotate" if is_x else None)
        status = self.state.status
        if action and status in ("ready", "playing"):
            if not repeat or action in REPEATS:
                self.act(action)
        elif action:
            pass  # The piece keys do nothing while paused or after the end.
        elif is_p and status != "over":
            if not repeat:
                self.toggle_pause()
        elif event.key == pygame.K_ESCAPE and status == "playing":
            self.state = play.pause(self.state)
        elif event.key in (pygame.K_RETURN, pygame.K_KP_ENTER) and status == "over":
            self.new_game()

    def press_pad(self, action: str) -> None:
        self.pad_pressed = action
        self.pad_timer = FIRST_REPEAT_SECONDS
        self.act(action)

    # Time

    def update(self, seconds: float) -> None:
        self.state = play.advance(self.rules, self.state, seconds, random.random)
        if self.pad_pressed in REPEATS:
            self.pad_timer -= seconds
            while self.pad_pressed and self.pad_timer <= 0:
                self.act(self.pad_pressed)
                self.pad_timer += REPEAT_SECONDS
        self.over_for = self.over_for + seconds if self.state.status == "over" else 0.0
        if self.state.best != self.saved_best:
            storage.save(BEST_KEY, self.state.best)
            self.saved_best = self.state.best

    # Drawing

    def readout(self) -> str:
        status, last = self.state.status, self.state.last_clear
        if status == "ready":
            return "Press an arrow key or Space to start."
        if status == "playing":
            if last is None:
                return "Fill a whole row to clear it."
            cleared = f"Cleared {plural(last.lines, 'row')}: {last.points:,} points."
            return f"{cleared} Level {last.level}!" if last.level else cleared
        if status == "paused":
            return "Paused. Press P to go on."
        return "The blocks reached the top."

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        state = self.state
        stats = [
            ("Score", f"{state.score:,}"),
            ("Lines", str(state.lines)),
            ("Level", str(play.level_for(state.lines))),
            ("Best", f"{state.best:,}"),
        ]

        # The cells as big as fit. Wide windows have the title and the numbers
        # to the left of the well, others above it.
        cell = max(MIN_CELL, min(MAX_CELL, (rect.height - 2 * FRAME - BELOW_WELL) // ROWS))
        wide = rect.width >= LEFT_WIDTH + LEFT_GAP + 2 * FRAME + COLS * cell + SIDE_GAP + SIDE_WIDTH
        top_height = 0
        if not wide:
            room = (rect.width - 2 * FRAME - SIDE_GAP - SIDE_WIDTH) // COLS
            width = 2 * FRAME + min(cell, room) * COLS + SIDE_GAP + SIDE_WIDTH
            top_height = 66 if is_one_line(width, stats) else 112
            cell = max(MIN_CELL, min(cell, (rect.height - top_height - 24 - 2 * FRAME - BELOW_WELL) // ROWS, room))
        play_width = 2 * FRAME + COLS * cell + SIDE_GAP + SIDE_WIDTH
        height = 2 * FRAME + ROWS * cell + BELOW_WELL
        if wide:
            left = rect.centerx - (LEFT_WIDTH + LEFT_GAP + play_width) // 2
            top = rect.y + max(0, (rect.height - height) // 2)
            self.draw_numbers(surface, left, top, stats)
            left += LEFT_WIDTH + LEFT_GAP
        else:
            left = rect.centerx - play_width // 2
            top = draw_top(surface, pygame.Rect(left, rect.y, play_width, top_height), stats) + 24

        self.frame_rect = pygame.Rect(left, top, COLS * cell + 2 * FRAME, ROWS * cell + 2 * FRAME)
        self.well_rect = pygame.Rect(left + FRAME, top + FRAME, COLS * cell, ROWS * cell)
        pygame.draw.rect(surface, theme.BOARD, self.frame_rect, border_radius=14)
        clip = surface.get_clip()
        surface.set_clip(self.well_rect.clip(clip))
        try:
            self.draw_well(surface, self.well_rect, cell)
        finally:
            # Also when the learner's code fails, so the crash screen and the guide still show.
            surface.set_clip(clip)

        side = pygame.Rect(self.frame_rect.right + SIDE_GAP, top, SIDE_WIDTH, self.frame_rect.height)
        self.draw_side(surface, side)

        # The line about the game, and the pad, under the well and the side.
        middle = (self.frame_rect.left + side.right) // 2
        ui.text(surface, self.readout(), 16, theme.MUTED, (middle, self.frame_rect.bottom + 24), "midtop")
        self.draw_pad(surface, middle, self.frame_rect.bottom + 24 + 24 + 14)

        if self.showing_result():
            badge = "New best" if state.is_record else None
            ui.result_panel(surface, self.frame_rect, "Game over", [self.readout()], f"{state.score:,}", badge, self.result_button)
        elif state.status == "paused":
            ui.result_panel(surface, self.frame_rect, "Paused", ["Press P to go on."], None, None, self.resume_button)

    def draw_numbers(self, surface: pygame.Surface, left: int, top: int, stats: list[tuple[str, str]]) -> None:
        """The title, and the numbers under it."""
        for index, word in enumerate(["Falling", "Blocks"]):
            ui.text(surface, word, 30, theme.TEXT, (left, top + index * 34), bold=True)
        y = top + 2 * 34 + 26
        for label, value in stats:
            ui.text(surface, label, 14, theme.MUTED, (left, y))
            ui.text(surface, value, 24, theme.TEXT, (left, y + 18), bold=True)
            y += 58

    def draw_well(self, surface: pygame.Surface, well_rect: pygame.Rect, cell: int) -> None:
        state = self.state
        pygame.draw.rect(surface, pictures.WELL, well_rect, border_radius=4)
        # Faint lines between the columns, to aim by.
        for col in range(COLS):
            surface.fill(pictures.WELL_LINE, (well_rect.x + col * cell, well_rect.y, 1, well_rect.height))
        pygame.draw.rect(surface, pictures.WELL_LINE, well_rect, width=1, border_radius=4)

        def place(col: int, row: int) -> tuple[int, int]:
            return (well_rect.x + col * cell, well_rect.y + row * cell)

        over = state.status == "over"
        dullness = min(1.0, self.over_for / FADE_SECONDS) if over else 0.0
        clearing = [row for row in state.clearing if isinstance(row, int)]
        progress = min(1.0, state.wait / CLEAR_SECONDS) if clearing else 0.0
        size = cell - 2

        rows = state.well if isinstance(state.well, (list, tuple)) else []
        for row_index, row in enumerate(rows[:ROWS]):
            if not isinstance(row, (list, tuple)):
                continue
            is_clearing = row_index in clearing
            for col, square in enumerate(row[:COLS]):
                if square not in pictures.COLORS:
                    continue
                x, y = place(col, row_index)
                if is_clearing:
                    self.draw_clearing(surface, square, x + 1, y + 1, size, progress)
                else:
                    surface.blit(pictures.block_for(square, size, dullness), (x + 1, y + 1))

        # Full rows light up, then shrink away.
        for row in clearing:
            if 0 <= row < ROWS:
                eased = cubic_bezier(0, 0, 0.58, 1, progress)
                flash = pygame.Surface((round(well_rect.width * (1 + 0.1 * eased)), max(1, round(cell * (1 - 0.8 * eased)))), pygame.SRCALPHA)
                flash.fill((255, 255, 255, round(255 * 0.85 * (1 - eased))))
                center = (well_rect.centerx, well_rect.y + row * cell + cell // 2)
                surface.blit(flash, flash.get_rect(center=center))

        piece = state.piece
        if piece is None:
            return
        piece_cells = [cell_ for cell_ in self.rules.cells_of(piece) if is_in_well(cell_)]
        taken = {tuple(cell_) for cell_ in piece_cells}
        # An outline where the piece would land, wherever the piece doesn't hide it.
        landed = play.landing(self.rules, state.well, piece)
        for col, row in [c for c in self.rules.cells_of(landed) if is_in_well(c) and tuple(c) not in taken]:
            x, y = place(col, row)
            surface.blit(pictures.ghost(piece.shape, cell - 4), (x + 2, y + 2))
        for col, row in piece_cells:
            x, y = place(col, row)
            surface.blit(pictures.block_for(piece.shape, size, dullness), (x + 1, y + 1))

    def draw_clearing(self, surface: pygame.Surface, shape: str, x: int, y: int, size: int, progress: float) -> None:
        """A block of a full row: brighter halfway, then squashed flat and gone."""
        brightness = 1 + 0.6 * (progress / 0.5 if progress < 0.5 else (1 - progress) / 0.5)
        shrink = cubic_bezier(0.42, 0, 1, 1, progress)
        height = round(size * (1 - shrink))
        if height < 1:
            return
        picture = pictures.block_for(shape, size, 0.0, round(brightness, 1))
        picture = pygame.transform.smoothscale(picture, (size, height)) if height != size else picture.copy()
        picture.set_alpha(round(255 * (1 - shrink)))
        surface.blit(picture, (x, y + (size - height) // 2))

    def draw_side(self, surface: pygame.Surface, side: pygame.Rect) -> None:
        """The next piece, the keys, and the Pause and New game buttons."""
        y = ui.text(surface, "Next", 13, theme.MUTED, (side.x, side.y + 2)).bottom + 6
        box = pygame.Rect(side.x, y, side.width, 72)
        pygame.draw.rect(surface, theme.BOARD, box, border_radius=12)
        self.draw_next(surface, box)
        y = box.bottom + 18
        for keys, meaning in KEYS:
            x = side.x
            for name in keys:
                if name in ARROW_NAMES:
                    picture = pictures.arrow(name, 12, theme.TEXT)
                    surface.blit(picture, (x, y + 4))
                    x += picture.get_width() + 5
                else:
                    x = ui.text(surface, name, 14, theme.TEXT, (x, y), bold=True).right + 5
            ui.text(surface, meaning, 14, theme.MUTED, (side.x + 60, y))
            y += 25
        y += 16
        status = self.state.status
        self.pause_button.label = {"ready": "Start", "paused": "Resume"}.get(status, "Pause")
        self.pause_button.enabled = status != "over"
        self.pause_button.rect = pygame.Rect(side.x, y, side.width, 40)
        self.new_button.rect = pygame.Rect(side.x, y + 48, side.width, 40)
        self.pause_button.draw(surface)
        self.new_button.draw(surface)

    def draw_next(self, surface: pygame.Surface, box: pygame.Rect) -> None:
        """The shape that comes next, as it will look when it comes in."""
        shape = self.state.next
        cells = [cell for cell in self.rules.cells_of(play.spawn(shape))[:16] if is_cell(cell)]
        if not cells:
            return
        left = min(col for col, _ in cells)
        top = min(row for _, row in cells)
        width = max(col for col, _ in cells) - left + 1
        height = max(row for _, row in cells) - top + 1
        if width > 4 or height > 4:
            return
        x0 = box.centerx - width * NEXT_CELL // 2
        y0 = box.centery - height * NEXT_CELL // 2
        picture = pictures.block_for(shape, NEXT_CELL - 2)
        for col, row in cells:
            surface.blit(picture, (x0 + (col - left) * NEXT_CELL + 1, y0 + (row - top) * NEXT_CELL + 1))

    def draw_pad(self, surface: pygame.Surface, middle: int, top: int) -> None:
        """Buttons for the mouse. Holding Left, Right or Down repeats, like holding a key."""
        total = len(PAD) * PAD_WIDTH + (len(PAD) - 1) * PAD_GAP
        mouse = pygame.mouse.get_pos()
        for index, action in enumerate(PAD):
            rect = pygame.Rect(middle - total // 2 + index * (PAD_WIDTH + PAD_GAP), top, PAD_WIDTH, PAD_HEIGHT)
            self.pad_rects[action] = rect
            pressed = action == self.pad_pressed
            fill = theme.ACCENT if pressed else theme.CONTROL
            edge = theme.ACCENT if pressed or rect.collidepoint(mouse) else theme.CONTROL_EDGE
            pygame.draw.rect(surface, fill, rect, border_radius=10)
            pygame.draw.rect(surface, edge, rect, width=1, border_radius=10)
            icon = pictures.pad_icon(action, 24, theme.ON_ACCENT if pressed else theme.TEXT)
            surface.blit(icon, icon.get_rect(center=rect.center))
