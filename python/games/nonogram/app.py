"""Nonogram on the screen: the clues, the grid, the clock and the buttons."""

from __future__ import annotations

import functools
import math
import random
from types import ModuleType
from typing import NamedTuple

import pygame

from games.nonogram import state as play
from games.nonogram.model import DEFAULT_SIZE, KINDS, SIZES, Cell, GameState, Tool
from games.shared import storage, theme, ui
from games.shared.app import GameApp
from games.shared.theme import mix

BEST_KEY = "nonogram.best"
ARROWS = {pygame.K_LEFT: (-1, 0), pygame.K_RIGHT: (1, 0), pygame.K_UP: (0, -1), pygame.K_DOWN: (0, 1)}
FILL_KEYS = (pygame.K_SPACE, pygame.K_RETURN, pygame.K_KP_ENTER)

# The board's own colors, the same as in the web version's nonogram.css.
EMPTY = (34, 55, 74)
EMPTY_LIT = (43, 68, 89)
INK = theme.WHITE_PIECE
CROSS = (138, 162, 181)
RULER = (74, 104, 128)
CLUE = (227, 235, 240)
CLUE_DONE = (95, 122, 143)
CLUE_LIT = mix(theme.BOARD, theme.WHITE, 0.08)
PICTURE_COLORS = {"red": theme.RED, "yellow": theme.YELLOW, "blue": theme.BLUE, "green": theme.GREEN, "purple": theme.PURPLE}

MARK_NAMES = {"empty": "Empty", "filled": "Filled", "crossed": "Crossed out"}
#: What a stroke does, by the mark it gives.
STROKE_VERBS = {"empty": "Clearing", "filled": "Filling", "crossed": "Crossing out"}

# Once it's solved, the filled squares join into the picture and take on its
# color, in a wave from the top left corner, and everything else fades away.
#: How long each square takes, and how much later each next diagonal starts.
WAVE_SECONDS = 0.45
WAVE_STEP = 0.045
RULER_FADE = 0.3
CLUE_FADE = 0.2
#: The picture appears first, then the result.
RESULT_DELAY = 1.6
RESULT_FADE = 0.2


def count(amount: int, noun: str) -> str:
    return f"{amount} {noun}{'' if amount == 1 else 's'}"


def px(value: float) -> int:
    """value rounded to a whole pixel, halves always up."""
    return math.floor(value + 0.5)


def new_seed() -> int:
    return random.randrange(2**32)


def other_tool(tool: Tool) -> Tool:
    return "cross" if tool == "fill" else "fill"


def mark_of(value) -> str:
    """A mark as drawn: anything that isn't one counts as empty."""
    return value if isinstance(value, str) and value in MARK_NAMES else "empty"


def clue_at(clues, index: int):
    """The clue of a line, or None if there is none."""
    return clues[index] if isinstance(clues, (list, tuple)) and 0 <= index < len(clues) else None


def numbers_of(clue) -> list:
    """The numbers to show for a clue: a 0 for a line with nothing filled."""
    return list(clue) if isinstance(clue, (list, tuple)) and len(clue) > 0 else [0]


def load_best() -> dict[int, int]:
    """The best times saved earlier, leaving out anything that isn't one."""
    stored = storage.load(BEST_KEY, {})
    best = {}
    if isinstance(stored, dict):
        for size in SIZES:
            seconds = stored.get(str(size))
            if isinstance(seconds, int) and not isinstance(seconds, bool) and seconds >= 0:
                best[size] = seconds
    return best


def save_best(best: dict[int, int]) -> None:
    storage.save(BEST_KEY, {str(size): seconds for size, seconds in best.items()})


def thick_line(surface: pygame.Surface, color, start, end, width: float) -> None:
    """A line width wide with round ends."""
    (x1, y1), (x2, y2) = start, end
    length = math.hypot(x2 - x1, y2 - y1) or 1
    nx, ny = -(y2 - y1) / length * width / 2, (x2 - x1) / length * width / 2
    pygame.draw.polygon(surface, color, [(x1 + nx, y1 + ny), (x2 + nx, y2 + ny), (x2 - nx, y2 - ny), (x1 - nx, y1 - ny)])
    for x, y in (start, end):
        pygame.draw.circle(surface, color, (x, y), width / 2)


@functools.cache
def cross_image(size: int, color, background) -> pygame.Surface:
    """The X on a square that is crossed out, size pixels across: the web
    version's 24 × 24 drawing, with smooth edges."""

    def paint(big: pygame.Surface, scale: int) -> None:
        k = size * scale / 24
        thick_line(big, color, (6.5 * k, 6.5 * k), (17.5 * k, 17.5 * k), 2.6 * k)
        thick_line(big, color, (17.5 * k, 6.5 * k), (6.5 * k, 17.5 * k), 2.6 * k)

    return ui.smooth((size, size), paint, background=background)


class Cursor(NamedTuple):
    cell: Cell
    #: "mouse" or "keyboard".
    source: str


class ToolButton(ui.Choice):
    """Fill or Cross, with a filled square or an X before the label."""

    ICON = 20

    def __init__(self, label: str, tool: Tool, action) -> None:
        super().__init__(label, action)
        self.tool = tool

    def width(self) -> int:
        return ui.text_size(self.label, 16, bold=True)[0] + self.ICON + 5 + 28

    def draw(self, surface: pygame.Surface) -> None:
        self.draw_with(surface, faded=False)

    def draw_faded(self, surface: pygame.Surface) -> None:
        self.draw_with(surface, faded=True)

    def draw_with(self, surface: pygame.Surface, faded: bool) -> None:
        label, self.label = self.label, ""
        super().draw_faded(surface) if faded else super().draw(surface)
        self.label = label
        filled = self.primary or self.selected
        fill = theme.ACCENT if filled else theme.CONTROL
        color = theme.ON_ACCENT if filled else theme.TEXT
        if faded:
            fill = mix(theme.PAGE, fill, 0.45)
            color = mix(fill, color, 0.45)
        elif not self.enabled:
            fill, color = theme.PAGE, theme.CONTROL_EDGE
        text_width = ui.text_size(label, 16, bold=True)[0]
        left = self.rect.centerx - (self.ICON + 5 + text_width) // 2
        icon = pygame.Rect(left, self.rect.centery - self.ICON // 2, self.ICON, self.ICON)
        if self.tool == "fill":
            square = round(self.ICON * 15 / 24)
            pygame.draw.rect(surface, color, pygame.Rect(0, 0, square, square).move(icon.x + (self.ICON - square) // 2, icon.y + (self.ICON - square) // 2), border_radius=2)
        else:
            surface.blit(cross_image(self.ICON, color, fill), icon)
        ui.text(surface, label, 16, color, (icon.right + 5, self.rect.centery), "midleft", bold=True)


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        #: Seconds since the game opened. The clock and the animations go by it.
        self.clock = 0.0
        self.state = play.start_game(rules, DEFAULT_SIZE, "picture", new_seed(), load_best())
        #: What a plain click does.
        self.mode: Tool = "fill"
        self.cursor: Cursor | None = None
        #: The mouse button that is down on the grid, if any.
        self.pressing: int | None = None
        #: Keys that are down, so a key that repeats marks only once.
        self.held: set[int] = set()
        self.result_hidden = False
        self.result_rect: pygame.Rect | None = None
        self.squares_rect = pygame.Rect(0, 0, 0, 0)
        self.squares_left = self.squares_top = 0.0
        self.unit = 1.0
        self.size_buttons = [ui.Choice(f"{size} × {size}", lambda size=size: self.new_game(size=size)) for size in SIZES]
        self.kind_buttons = [ui.Choice("Picture", lambda: self.new_game(kind="picture")), ui.Choice("Random", lambda: self.new_game(kind="random"))]
        self.tool_buttons = [ToolButton("Fill", "fill", lambda: self.set_mode("fill")), ToolButton("Cross", "cross", lambda: self.set_mode("cross"))]
        self.undo_button = ui.Button("Undo", self.undo)
        self.clear_button = ui.Button("Clear", self.clear)
        self.new_button = ui.Button("New game", self.new_game)
        self.result_buttons = [ui.Button("New game", self.new_game, primary=True), ui.Button("See picture", self.see_picture)]

    # Actions

    def new_game(self, size: int | None = None, kind: str | None = None) -> None:
        """A new puzzle. Picking the size or the kind it already has does nothing."""
        state = self.state
        if (size is not None and size == state.size) or (kind is not None and kind == state.kind):
            return
        if size is not None and size != state.size:
            self.cursor = None
        self.state = play.new_game(self.rules, state, size or state.size, kind or state.kind, new_seed())
        self.pressing = None
        self.result_hidden = False

    def set_mode(self, tool: Tool) -> None:
        self.mode = tool

    def undo(self) -> None:
        self.state = play.undo(self.state)

    def clear(self) -> None:
        self.state = play.clear(self.state)

    def see_picture(self) -> None:
        self.result_hidden = True

    def changed(self, before: GameState) -> None:
        if self.state.best != before.best:
            save_best(self.state.best)

    def press(self, cell: Cell, tool: Tool) -> None:
        self.state = play.press(self.rules, self.state, cell, tool, self.clock)

    def release(self) -> None:
        before = self.state
        self.state = play.release(self.rules, self.state, self.clock)
        self.changed(before)

    # What is where

    def is_over(self) -> bool:
        return play.is_over(self.state)

    def result_visible(self) -> bool:
        ended = self.state.ended_at
        return ended is not None and not self.result_hidden and self.clock - ended >= RESULT_DELAY

    def seconds(self) -> int:
        state = self.state
        start = state.started_at
        end = state.ended_at if state.ended_at is not None else max(self.clock, start if start is not None else self.clock)
        return play.seconds_between(start, end)

    def cell_at(self, pos: tuple[int, int]) -> Cell:
        """The square at pos, or the nearest one if pos is off the grid."""
        last = self.state.size - 1

        def clamp(value: float) -> int:
            return max(0, min(last, math.floor(value / self.unit)))

        return Cell(clamp(pos[0] - self.squares_left), clamp(pos[1] - self.squares_top))

    def lit(self) -> Cell | None:
        """The square whose row and column light up: the stroke's, or the cursor's."""
        if self.is_over():
            return None
        if self.state.stroke is not None:
            return self.state.stroke.to
        return self.cursor.cell if self.cursor else None

    # Input

    def buttons(self) -> list[ui.Button]:
        return [*self.size_buttons, *self.kind_buttons, *self.tool_buttons, self.undo_button, self.clear_button, self.new_button]

    def handle_event(self, event: pygame.event.Event) -> None:
        if event.type == pygame.MOUSEBUTTONDOWN and self.result_visible() and self.result_rect and self.result_rect.collidepoint(event.pos):
            any(button.handle(event) for button in self.result_buttons)
            return
        if self.pressing is None and any(button.handle(event) for button in self.buttons()):
            return
        if event.type == pygame.MOUSEBUTTONDOWN:
            self.mouse_down(event)
        elif event.type == pygame.MOUSEMOTION:
            self.mouse_move(event.pos)
        elif event.type == pygame.MOUSEBUTTONUP:
            self.mouse_up(event)
        elif event.type == pygame.KEYDOWN:
            self.key_down(event)
        elif event.type == pygame.KEYUP:
            self.held.discard(event.key)

    def mouse_down(self, event: pygame.event.Event) -> None:
        """A left click fills, a right click crosses out (or the other way
        round, with Cross picked), and holding the button down paints a line."""
        if event.button not in (1, 3) or not self.squares_rect.collidepoint(event.pos):
            return
        if self.is_over() or self.pressing is not None:
            return
        cell = self.cell_at(event.pos)
        self.pressing = event.button
        self.cursor = Cursor(cell, "mouse")
        self.press(cell, self.mode if event.button == 1 else other_tool(self.mode))

    def mouse_move(self, pos: tuple[int, int]) -> None:
        cell = self.cell_at(pos)
        if self.pressing is not None:
            self.state = play.drag(self.rules, self.state, cell)
            self.cursor = Cursor(cell, "mouse")
        elif self.squares_rect.collidepoint(pos):
            self.cursor = Cursor(cell, "mouse")
        elif self.cursor is not None and self.cursor.source == "mouse":
            self.cursor = None

    def mouse_up(self, event: pygame.event.Event) -> None:
        if event.button != self.pressing:
            return
        self.pressing = None
        self.release()

    def key_down(self, event: pygame.event.Event) -> None:
        if event.mod & pygame.KMOD_ALT:
            return
        if event.mod & (pygame.KMOD_CTRL | pygame.KMOD_META):
            if event.key == pygame.K_z:
                self.undo()
            return
        last = self.state.size - 1
        here = self.cursor.cell if self.cursor else Cell(0, 0)
        if event.key in ARROWS:
            dx, dy = ARROWS[event.key]
            if self.cursor:
                here = Cell(max(0, min(last, here.col + dx)), max(0, min(last, here.row + dy)))
            self.cursor = Cursor(here, "keyboard")
        elif event.key in FILL_KEYS or event.key == pygame.K_x:
            is_repeat = event.key in self.held
            self.held.add(event.key)
            if not self.is_over() and not is_repeat and self.pressing is None:
                self.press(here, "cross" if event.key == pygame.K_x else "fill")
                self.release()
            self.cursor = Cursor(here, "keyboard")

    def update(self, seconds: float) -> None:
        self.clock += seconds

    # Words

    def summary(self) -> str:
        name = self.state.name
        return f"Solved! It’s {name}." if name else "Solved! Every row and column fits its numbers."

    def about_line(self, name: str, clue, line) -> str:
        """Such as "Row 3: 2 1, done."."""
        done = ", done" if self.rules.line_done(line, clue if clue is not None else []) else ""
        return f"{name}: {' '.join(str(number) for number in numbers_of(clue))}{done}."

    def describe(self) -> str:
        """The line under the grid: about a stroke, or the cursor's lines."""
        state, rules = self.state, self.rules
        if self.is_over():
            return self.summary()
        stroke = state.stroke
        if stroke is not None:
            changes = sum(1 for before, after in zip(stroke.before, state.grid) for old, new in zip(before, after) if old != new)
            if changes > 1:
                return f"{STROKE_VERBS.get(mark_of(stroke.mark), 'Marking')} {count(changes, 'square')}."
        if self.cursor is None:
            main, other = ("fill", "cross it out") if self.mode == "fill" else ("cross out", "fill it")
            return f"Click to {main} a square, right-click to {other}. Drag to mark a line."
        cell = self.cursor.cell
        parts = [
            self.about_line(f"Row {cell.row + 1}", clue_at(state.clues.rows, cell.row), rules.row_of(state.grid, cell.row)),
            self.about_line(f"Column {cell.col + 1}", clue_at(state.clues.columns, cell.col), rules.column_of(state.grid, cell.col)),
        ]
        if self.cursor.source == "keyboard":
            parts.insert(0, f"{MARK_NAMES[mark_of(rules.cell_at(state.grid, cell))]} square.")
        return " ".join(parts)

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        state = self.state
        best = state.best.get(state.size)
        stats = [("Time", play.format_time(self.seconds())), ("Best", "–" if best is None else play.format_time(best))]
        # The board is square, as big as the header, the line under it and the buttons leave room for.
        side = max(160, min(600, rect.width - 20, rect.height - 66 - 14 - 20 - 58 - 96))
        column = pygame.Rect(0, 0, side + 20, rect.height)
        column.midtop = rect.midtop
        top = ui.header(surface, column, "Nonogram", stats) + 14
        inner = pygame.Rect(column.x + 10, top + 10, side, side)
        ui.board_frame(surface, inner)
        frame = inner.inflate(20, 20)
        self.draw_board(surface, inner)
        ui.text(surface, self.describe(), 16, theme.MUTED, (frame.x, frame.bottom + 10), wrap=frame.width)
        self.draw_controls(surface, frame, frame.bottom + 64)

        self.result_rect = None
        if self.result_visible():
            self.draw_result(surface, frame)

    def wave(self, col: int, row: int) -> float:
        """How far the square has turned into part of the picture, from 0 to 1."""
        ended = self.state.ended_at
        if ended is None:
            return 0.0
        return theme.ease_in_out((self.clock - ended - (col + row) * WAVE_STEP) / WAVE_SECONDS)

    def draw_board(self, surface: pygame.Surface, inner: pygame.Rect) -> None:
        state, rules = self.state, self.rules
        size, grid = state.size, state.grid
        over = self.is_over()
        since = self.clock - state.ended_at if state.ended_at is not None else 0.0
        rows = [clue_at(state.clues.rows, index) for index in range(size)]
        columns = [clue_at(state.clues.columns, index) for index in range(size)]

        # The clues get a band on the top and the left, as wide as the longest
        # clue needs, in squares.
        longest = max(len(numbers_of(clue)) for clue in rows + columns)
        band = 0.53 * longest + 0.4
        unit = inner.width / (size + band)
        self.unit = unit
        left, top = inner.x + band * unit, inner.y + band * unit
        self.squares_left, self.squares_top = left, top
        self.squares_rect = pygame.Rect(px(left), px(top), px(left + size * unit) - px(left), px(top + size * unit) - px(top))
        pad = max(1.0, unit * 0.06)
        lit = self.lit()

        # The numbers of each line, muted once the line matches them.
        font_size = max(8, round(unit * 0.44))
        line_height = font_size * 1.2
        clue_fade = min(1.0, since / CLUE_FADE) if over else 0.0

        def clue_color(clue, line) -> tuple:
            done = bool(rules.line_done(line, clue if clue is not None else []))
            return mix(CLUE_DONE if done else CLUE, CLUE_DONE, clue_fade)

        for col, clue in enumerate(columns):
            box = pygame.Rect(px(left + col * unit + pad), inner.y, px(left + (col + 1) * unit - pad) - px(left + col * unit + pad), px(top) - inner.y)
            if lit is not None and lit.col == col:
                pygame.draw.rect(surface, CLUE_LIT, box, border_radius=round(unit * 0.2))
            color = clue_color(clue, rules.column_of(grid, col))
            numbers = numbers_of(clue)
            bottom = top - unit * 0.18
            for index, number in enumerate(numbers):
                middle = bottom - (len(numbers) - index - 0.5) * line_height
                ui.text(surface, str(number), font_size, color, (box.centerx, px(middle)), "center", bold=True)
        for row, clue in enumerate(rows):
            box = pygame.Rect(inner.x, px(top + row * unit + pad), px(left) - inner.x, px(top + (row + 1) * unit - pad) - px(top + row * unit + pad))
            if lit is not None and lit.row == row:
                pygame.draw.rect(surface, CLUE_LIT, box, border_radius=round(unit * 0.2))
            color = clue_color(clue, rules.row_of(grid, row))
            texts = [str(number) for number in numbers_of(clue)]
            gap = font_size * 0.45
            widths = [ui.text_size(text, font_size, bold=True)[0] for text in texts]
            x = left - unit * 0.25 - sum(widths) - gap * (len(texts) - 1)
            for text, width in zip(texts, widths):
                ui.text(surface, text, font_size, color, (px(x), box.centery), "midleft", bold=True)
                x += width + gap

        # A thicker line every 5 squares, in the gap between them.
        ruler = mix(theme.BOARD, RULER, 1 - min(1.0, since / RULER_FADE)) if over else RULER
        length = px(left + size * unit)
        for index in range(5, size, 5):
            pygame.draw.rect(surface, ruler, (px(left), px(top + index * unit) - 1, length - px(left), 2))
            pygame.draw.rect(surface, ruler, (px(left + index * unit) - 1, px(top), 2, px(top + size * unit) - px(top)))

        def is_filled(col: int, row: int) -> bool:
            return mark_of(rules.cell_at(grid, Cell(col, row))) == "filled"

        radius = unit * 0.14
        picture = PICTURE_COLORS.get(state.color, theme.BLUE)
        focus: tuple[pygame.Rect, list[int]] | None = None
        for row in range(size):
            for col in range(size):
                x0, y0 = left + col * unit, top + row * unit
                mark = mark_of(rules.cell_at(grid, Cell(col, row)))
                t = self.wave(col, row) if over else 0.0
                is_lit = lit is not None and (lit.col == col or lit.row == row)
                here = lit is not None and lit.col == col and lit.row == row
                if mark == "filled":
                    # A filled square reaches over to a filled neighbor, so runs
                    # show as bars with a thin seam between their squares.
                    up, down, west, east = is_filled(col, row - 1), is_filled(col, row + 1), is_filled(col - 1, row), is_filled(col + 1, row)

                    def inset(joined: bool) -> float:
                        return (0.5 if joined else pad) * (1 - t)

                    face = pygame.Rect(px(x0 + inset(west)), px(y0 + inset(up)), 0, 0)
                    face.width, face.height = px(x0 + unit - inset(east)) - face.x, px(y0 + unit - inset(down)) - face.y
                    r = round(radius * (1 - t))
                    corners = [0 if up or west else r, 0 if up or east else r, 0 if down or west else r, 0 if down or east else r]
                    fill = mix(INK, picture, t)
                else:
                    face = pygame.Rect(px(x0 + pad), px(y0 + pad), 0, 0)
                    face.width, face.height = px(x0 + unit - pad) - face.x, px(y0 + unit - pad) - face.y
                    fill = EMPTY_LIT if is_lit else EMPTY
                    corners = [round(radius)] * 4
                    if t >= 1:
                        continue
                    if t > 0:
                        scale = 1 - 0.6 * t
                        center = face.center
                        face.size = (max(1, round(face.width * scale)), max(1, round(face.height * scale)))
                        face.center = center
                        corners = [round(radius * scale)] * 4
                        fill = mix(fill, theme.BOARD, t)
                tl, tr, bl, br = corners
                pygame.draw.rect(surface, fill, face, border_top_left_radius=tl, border_top_right_radius=tr, border_bottom_left_radius=bl, border_bottom_right_radius=br)
                if mark == "crossed":
                    shape = max(4, round(face.width * 0.7))
                    image = cross_image(shape, CROSS, fill if t == 0 else EMPTY)
                    if t > 0:
                        image = image.copy()
                        image.set_alpha(round(255 * (1 - t)))
                    surface.blit(image, image.get_rect(center=face.center))
                if here and self.cursor is not None and self.cursor.source == "keyboard" and state.stroke is None:
                    focus = (face, corners)
                elif here:
                    ring = theme.BLUE if mark == "filled" else mix(fill, theme.WHITE, 0.55)
                    width = max(2, round(unit * 0.06))
                    pygame.draw.rect(surface, ring, face, width=width, border_top_left_radius=tl, border_top_right_radius=tr, border_bottom_left_radius=bl, border_bottom_right_radius=br)
        if focus is not None:
            face, corners = focus
            width = max(2, round(unit * 0.08))
            offset = max(1, round(pad * 0.5))
            grow = offset + width
            tl, tr, bl, br = (corner + grow if corner else 0 for corner in corners)
            pygame.draw.rect(surface, theme.YELLOW, face.inflate(grow * 2, grow * 2), width=width,
                             border_top_left_radius=tl, border_top_right_radius=tr, border_bottom_left_radius=bl, border_bottom_right_radius=br)

    def draw_controls(self, surface: pygame.Surface, frame: pygame.Rect, y: int) -> None:
        state = self.state
        over = self.is_over()
        actions = [self.undo_button, self.clear_button, self.new_button]
        # Wide enough for both rows, even beside a small board.
        tools_width = sum(button.width() for button in self.tool_buttons) + 6 + 24 + sum(button.width() for button in actions) + 16
        width = max(frame.width, tools_width)
        left = frame.centerx - width // 2
        right = left + width
        ui.choice_row(surface, "Size", self.size_buttons, left, y, selected=SIZES.index(state.size))
        ui.choice_row(surface, "Puzzle", self.kind_buttons, right, y, selected=KINDS.index(state.kind), align="right")
        ui.layout_row(self.tool_buttons, left, y + 50, gap=6)
        for button in self.tool_buttons:
            button.selected = button.tool == self.mode
            button.enabled = not over
            if over:
                button.draw_faded(surface)
            else:
                button.draw(surface)
        self.undo_button.enabled = not over and bool(state.past)
        self.clear_button.enabled = not over and any(mark != "empty" for line in state.grid for mark in line)
        ui.layout_row(actions, right, y + 50, gap=8, align="right")
        for button in actions:
            button.draw(surface)

    def draw_result(self, surface: pygame.Surface, frame: pygame.Rect) -> None:
        state = self.state
        name = state.name
        title = f"It’s {name}!" if name else "Solved!"
        lines = ["Solved in" if name else f"Random {state.size} × {state.size} puzzle, in"]
        seconds = play.seconds_between(state.started_at, state.ended_at or 0)
        badge = "New best" if state.is_record else None
        shown = theme.ease_out((self.clock - (state.ended_at or 0) - RESULT_DELAY) / RESULT_FADE)
        if shown >= 1:
            self.result_rect = ui.result_panel(surface, frame, title, lines, play.format_time(seconds), badge, buttons=self.result_buttons, primary=0)
            return
        # Fading in and rising into place.
        layer = pygame.Surface(surface.get_size(), pygame.SRCALPHA)
        self.result_rect = ui.result_panel(layer, frame, title, lines, play.format_time(seconds), badge, buttons=self.result_buttons, primary=0)
        layer.set_alpha(round(255 * shown))
        surface.blit(layer, (0, round(8 * (1 - shown))))
