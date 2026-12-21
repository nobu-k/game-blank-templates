"""Minesweeper on the screen: the board, the numbers, the timer and the buttons."""

from __future__ import annotations

import functools
import math
import random
from types import ModuleType

import pygame

from games.minesweeper import state as play
from games.minesweeper.model import LEVELS, LOST, READY, WON, Cell
from games.shared import storage, theme, ui
from games.shared.theme import mix
from games.shared.app import GameApp

BEST_KEY = "minesweeper.best"
COVERED = (76, 106, 132)
COVERED_LIT = (98, 131, 160)
REVEALED = (221, 229, 235)
INK = (22, 36, 47)
FLAG_WHITE = (242, 245, 247)
#: The classic colors, each number its own.
NUMBER_COLORS = {
    1: (31, 95, 209),
    2: (29, 125, 58),
    3: (209, 45, 38),
    4: (35, 48, 143),
    5: (138, 31, 26),
    6: (13, 125, 134),
    7: (22, 36, 47),
    8: (102, 115, 125),
}
ARROWS = {pygame.K_LEFT: (-1, 0), pygame.K_RIGHT: (1, 0), pygame.K_UP: (0, -1), pygame.K_DOWN: (0, 1)}
#: How long the board stays in view after the game ends, before the result shows.
RESULT_DELAY = 0.5
#: Shapes are drawn this many times bigger, then scaled down, for smooth edges.
SUPERSAMPLE = 4


def plural(amount: int, noun: str) -> str:
    return f"{amount} {noun}{'' if amount == 1 else 's'}"


def new_seed() -> int:
    return random.randrange(2**32)


def load_best() -> dict[str, int]:
    stored = storage.load(BEST_KEY, {})
    best = {}
    if isinstance(stored, dict):
        for level in LEVELS:
            seconds = stored.get(level.id)
            if isinstance(seconds, int) and not isinstance(seconds, bool) and seconds >= 0:
                best[level.id] = seconds
    return best


def thick_line(surface: pygame.Surface, color, start, end, width: float) -> None:
    """A line with round ends."""
    (x1, y1), (x2, y2) = start, end
    length = math.hypot(x2 - x1, y2 - y1) or 1
    nx, ny = -(y2 - y1) / length * width / 2, (x2 - x1) / length * width / 2
    pygame.draw.polygon(surface, color, [(x1 + nx, y1 + ny), (x2 + nx, y2 + ny), (x2 - nx, y2 - ny), (x1 - nx, y1 - ny)])
    for point in (start, end):
        pygame.draw.circle(surface, color, point, width / 2)


@functools.cache
def shape(kind: str, size: int) -> pygame.Surface:
    """A "flag", a "wrong flag" (crossed out) or a "mine", size pixels square,
    drawn on the same 24 × 24 grid as the web version's pictures."""
    big = pygame.Surface((size * SUPERSAMPLE, size * SUPERSAMPLE), pygame.SRCALPHA)
    k = size * SUPERSAMPLE / 24

    def at(x: float, y: float) -> tuple[float, float]:
        return (x * k, y * k)

    if kind == "mine":
        for start, end in [((12, 3.5), (12, 20.5)), ((3.5, 12), (20.5, 12)), ((6, 6), (18, 18)), ((18, 6), (6, 18))]:
            thick_line(big, INK, at(*start), at(*end), 2.2 * k)
        pygame.draw.circle(big, INK, at(12, 12), 5.75 * k)
        pygame.draw.circle(big, theme.WHITE, at(10, 10), 1.6 * k)
    else:
        pygame.draw.rect(big, FLAG_WHITE, pygame.FRect(*at(10.25, 3.5), 2.25 * k, 14 * k))
        corner = round(1.25 * k)
        pygame.draw.rect(big, FLAG_WHITE, pygame.FRect(*at(5.25, 17), 12.75 * k, 3 * k), border_top_left_radius=corner, border_top_right_radius=corner)
        pygame.draw.polygon(big, theme.RED, [at(12.5, 3.5), at(20.5, 8), at(12.5, 12.5)])
        if kind == "wrong flag":
            thick_line(big, theme.YELLOW, at(5, 5), at(19, 19), 2.5 * k)
            thick_line(big, theme.YELLOW, at(19, 5), at(5, 19), 2.5 * k)
    return pygame.transform.smoothscale(big, (size, size))


def draw_covered(surface: pygame.Surface, rect: pygame.Rect, color, bevel: int) -> None:
    """A raised square: lighter along its top edge, darker along its bottom."""
    radius = max(2, round(rect.width * 0.18))
    pygame.draw.rect(surface, mix(color, (255, 255, 255), 0.14), rect, border_radius=radius)
    pygame.draw.rect(surface, mix(color, (0, 0, 0), 0.16), (rect.x, rect.y + bevel, rect.width, rect.height - bevel), border_radius=radius)
    pygame.draw.rect(surface, color, (rect.x, rect.y + bevel, rect.width, rect.height - 2 * bevel), border_radius=radius)


def result_panel(
    surface: pygame.Surface,
    over: pygame.Rect,
    title: str,
    lines: list[str],
    score: str,
    note: str | None,
    badge: str | None,
    after: list[str],
    buttons: list[ui.Button],
) -> None:
    """ui.result_panel with the parts the web version's panel has here: a
    smaller note after the score ("of 71"), lines under the score, and two
    buttons. It also grows to fit the score and its badge. It stays here
    because its lines under the score are full size, not ui.result_panel's
    small notes."""
    note_width = ui.text_size(note, 20, bold=True)[0] + 8 if note else 0
    badge_width = ui.text_size(badge, 13, bold=True)[0] + 18 if badge else 0
    score_width = ui.text_size(score, 34, bold=True)[0] + note_width + (badge_width + 10 if badge else 0)
    buttons_width = sum(button.width() for button in buttons) + 8 * (len(buttons) - 1)
    texts = [ui.text_size(title, 22, bold=True)[0], score_width, buttons_width, 220] + [ui.text_size(line, 16)[0] for line in lines + after]
    rect = pygame.Rect(0, 0, max(texts) + 64, 60 + 22 * len(lines) + 48 + 22 * len(after) + 56)
    rect.center = over.center
    pygame.draw.rect(surface, (8, 14, 20), rect.move(0, 8), border_radius=14)
    pygame.draw.rect(surface, theme.CONTROL, rect, border_radius=14)
    y = ui.text(surface, title, 22, theme.TEXT, (rect.centerx, rect.y + 20), "midtop", bold=True).bottom + 4
    for line in lines:
        y = ui.text(surface, line, 16, theme.MUTED, (rect.centerx, y), "midtop").bottom
    score_rect = ui.text(surface, score, 34, theme.TEXT, (rect.centerx - score_width // 2, y + 6), bold=True)
    if note:
        ui.text(surface, note, 20, theme.MUTED, (score_rect.right + 8, score_rect.bottom - 8), "bottomleft", bold=True)
    if badge:
        badge_rect = pygame.Rect(score_rect.right + note_width + 10, score_rect.centery - 12, badge_width, 24)
        pygame.draw.rect(surface, theme.YELLOW, badge_rect, border_radius=12)
        ui.text(surface, badge, 13, (74, 50, 0), badge_rect.center, "center", bold=True)
    y = score_rect.bottom
    for line in after:
        y = ui.text(surface, line, 16, theme.MUTED, (rect.centerx, y), "midtop").bottom
    ui.layout_row(buttons, rect.centerx - buttons_width // 2, y + 12)
    for button in buttons:
        button.draw(surface)


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state = play.start_game(LEVELS[0].id, new_seed(), load_best())
        #: Seconds since the game opened. The timer and the result panel go by it.
        self.clock = 0.0
        #: The square the mouse or the keyboard points at.
        self.cursor: Cell | None = None
        self.keyboard = False
        self.result_hidden = False
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.pitch = 1
        self.level_buttons = [self.level_button(level.id, level.name) for level in LEVELS]
        self.new_button = ui.Button("New game", self.new_game)
        self.result_buttons = [ui.Button("New game", self.new_game, primary=True), ui.Button("See board", self.hide_result)]

    # Actions

    def level_button(self, level_id: str, name: str) -> ui.Button:
        return ui.Button(name, lambda: self.new_game(level_id))

    @property
    def level(self):
        return play.level_of(self.state.level)

    def new_game(self, level_id: str | None = None) -> None:
        if level_id is not None and level_id != self.state.level:
            self.cursor = None
        self.state = play.new_game(self.state, level_id or self.state.level, new_seed())
        self.result_hidden = False

    def hide_result(self) -> None:
        self.result_hidden = True

    def open_square(self, cell: Cell) -> None:
        before = self.state.best
        self.state = play.open_square(self.rules, self.state, cell, self.clock)
        if self.state.best != before:
            storage.save(BEST_KEY, self.state.best)

    def flag(self, cell: Cell) -> None:
        self.state = play.flag(self.rules, self.state, cell)

    def result_visible(self) -> bool:
        ended = self.state.ended_at
        return play.is_over(self.state) and not self.result_hidden and ended is not None and self.clock - ended >= RESULT_DELAY

    # Input

    def cell_at(self, pos: tuple[int, int]) -> Cell | None:
        rect = self.board_rect
        if not rect.collidepoint(pos):
            return None
        size = self.level.size
        col = min(size - 1, (pos[0] - rect.x) // self.pitch)
        row = min(size - 1, (pos[1] - rect.y) // self.pitch)
        return Cell(col, row)

    def handle_event(self, event: pygame.event.Event) -> None:
        buttons = [*self.level_buttons, self.new_button]
        if self.result_visible():
            buttons += self.result_buttons
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.MOUSEMOTION:
            cell = self.cell_at(event.pos)
            if cell is not None:
                self.cursor, self.keyboard = cell, False
            elif not self.keyboard:
                self.cursor = None
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button in (1, 3):
            cell = self.cell_at(event.pos)
            if cell is None:
                return
            self.cursor, self.keyboard = cell, False
            if event.button == 1:
                self.open_square(cell)
            else:
                self.flag(cell)
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.mod & (pygame.KMOD_CTRL | pygame.KMOD_META | pygame.KMOD_ALT):
            return
        size = self.level.size
        cell = self.cursor
        if event.key in ARROWS:
            dx, dy = ARROWS[event.key]
            if cell is None:
                self.cursor = Cell(0, 0)
            else:
                self.cursor = Cell(max(0, min(size - 1, cell.col + dx)), max(0, min(size - 1, cell.row + dy)))
        elif event.key in (pygame.K_RETURN, pygame.K_KP_ENTER, pygame.K_SPACE):
            if cell is not None:
                self.open_square(cell)
            self.cursor = cell or Cell(0, 0)
        elif event.key == pygame.K_f:
            if cell is not None:
                self.flag(cell)
            self.cursor = cell or Cell(0, 0)
        else:
            return
        self.keyboard = True

    def update(self, seconds: float) -> None:
        self.clock += seconds

    # What to show

    def seconds(self) -> int:
        started, ended = self.state.started_at, self.state.ended_at
        return play.seconds_between(started, ended if ended is not None else max(self.clock, started or self.clock))

    def near(self) -> list[Cell]:
        """Around a revealed number under the cursor: the covered squares it is about."""
        board = self.state.board
        square = play.square_at(board, self.cursor) if self.cursor else None
        if play.is_over(self.state) or square is None or not square.is_revealed:
            return []
        cells = []
        for neighbor in self.rules.neighbors_of(self.cursor, len(board)):
            other = play.square_at(board, Cell(*neighbor))
            if other is not None and not other.is_revealed and not other.is_flagged:
                cells.append(Cell(*neighbor))
        return cells

    def describe(self) -> str:
        """One line about the square under the cursor, or about the game."""
        board, phase = self.state.board, self.state.phase
        if phase == WON:
            return "Board cleared! Every mine is flagged."
        if phase == LOST:
            return "Boom! That was a mine."
        cell = self.cursor
        square = play.square_at(board, cell) if cell else None
        if cell is None or square is None:
            return "Pick a square to start: it's never a mine." if phase == READY else "Right-click to flag a mine."

        where = f"Row {cell.row + 1}, column {cell.col + 1}: " if self.keyboard else ""

        def sentence(text: str) -> str:
            return where + text if where else text[0].upper() + text[1:]

        if square.is_flagged:
            how = "Press F" if self.keyboard else "Right-click"
            return sentence(f"flagged. {how} to take the flag away.")
        if not square.is_revealed:
            return f"{where}covered. Enter digs, F flags." if self.keyboard else "Click to dig, right-click to flag."

        mines = self.rules.count_mines_around(board, cell)
        if mines == 0:
            return sentence("no mines around.")
        neighbors = [play.square_at(board, Cell(*each)) for each in self.rules.neighbors_of(cell, len(board))]
        neighbors = [each for each in neighbors if each is not None]
        flags = len([each for each in neighbors if each.is_flagged])
        is_done = all(each.is_revealed or each.is_flagged for each in neighbors)
        if flags != mines or is_done:
            return sentence(f"{plural(mines, 'mine')} around, {flags} flagged.")
        how = "press Enter" if self.keyboard else "click"
        return sentence(f"{plural(mines, 'mine')}, {plural(flags, 'flag')}: {how} to reveal the rest.")

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        level = self.level
        best = self.state.best.get(level.id)
        stats = [
            ("Mines", str(self.rules.mines_left(self.state.board, level.mines))),
            ("Time", str(self.seconds())),
            ("Best", "–" if best is None else str(best)),
        ]
        # The board gets whatever room the header and the controls leave.
        top = rect.y + 66 + 24
        side = max(level.size * 8, min(rect.width - 20, rect.bottom - top - 112, 600))
        self.pitch = side // level.size
        gap = max(1, round(self.pitch * 0.05))
        width = self.pitch * level.size - gap
        self.board_rect = pygame.Rect(0, 0, width, width)
        self.board_rect.midtop = (rect.centerx, top)
        frame = self.board_rect.inflate(20, 20)

        ui.header(surface, pygame.Rect(frame.x, rect.y, frame.width, 66), "Minesweeper", stats)
        ui.board_frame(surface, self.board_rect)
        self.draw_squares(surface, gap)

        ui.text(surface, self.describe(), 16, theme.MUTED, (frame.x, frame.bottom + 8))
        controls_y = frame.bottom + 42
        label = ui.text(surface, "Level", 16, theme.MUTED, (frame.x, controls_y + 20), "midleft")
        for button, each in zip(self.level_buttons, LEVELS):
            button.selected = each.id == level.id
        ui.layout_row(self.level_buttons, label.right + 10, controls_y, gap=6)
        ui.layout_row([self.new_button], frame.right, controls_y, align="right")
        for button in [*self.level_buttons, self.new_button]:
            button.draw(surface)

        if self.result_visible():
            self.draw_result(surface)

    def draw_squares(self, surface: pygame.Surface, gap: int) -> None:
        board, phase = self.state.board, self.state.phase
        size = self.level.size
        is_over = play.is_over(self.state)
        near = set(self.near())
        exploded = set(self.state.exploded)
        square_size = self.pitch - gap
        bevel = max(1, round(self.pitch * 0.04))
        number_font = max(10, round(self.pitch * 0.6))
        picture = round(square_size * 0.78)
        for row, squares in enumerate(board[:size]):
            for col, square in enumerate(squares[:size]):
                cell = Cell(col, row)
                face = pygame.Rect(self.board_rect.x + col * self.pitch, self.board_rect.y + row * self.pitch, square_size, square_size)
                if not square.is_revealed:
                    lit = cell in near or (not is_over and not self.keyboard and cell == self.cursor)
                    draw_covered(surface, face, COVERED_LIT if lit else COVERED, bevel)
                    if square.is_flagged:
                        # After a loss, a flag without a mine under it gets crossed out.
                        kind = "wrong flag" if phase == LOST and not square.is_mine else "flag"
                        surface.blit(shape(kind, picture), shape(kind, picture).get_rect(center=face.center))
                    continue
                fill = theme.RED if cell in exploded else REVEALED
                pygame.draw.rect(surface, fill, face, border_radius=max(1, round(square_size * 0.1)))
                if square.is_mine:
                    surface.blit(shape("mine", picture), shape("mine", picture).get_rect(center=face.center))
                    continue
                mines = self.rules.count_mines_around(board, cell)
                if mines > 0:
                    color = NUMBER_COLORS.get(mines, INK)
                    ui.text(surface, str(mines), number_font, color, face.center, "center", bold=True)
        if self.keyboard and self.cursor is not None:
            # A white ring in the gap around the square, so it shows on any square.
            face = pygame.Rect(self.board_rect.x + self.cursor.col * self.pitch, self.board_rect.y + self.cursor.row * self.pitch, square_size, square_size)
            offset = max(1, round(self.pitch * 0.02))
            thickness = max(2, round(self.pitch * 0.06))
            ring = face.inflate(2 * (offset + thickness), 2 * (offset + thickness))
            pygame.draw.rect(surface, theme.WHITE, ring, width=thickness, border_radius=round(square_size * 0.18) + offset + thickness)

    def draw_result(self, surface: pygame.Surface) -> None:
        level = self.level
        if self.state.phase == WON:
            seconds = play.seconds_between(self.state.started_at, self.state.ended_at or 0)
            badge = "New best" if self.state.is_record else None
            result_panel(surface, self.board_rect, "Board cleared!", [f"All {level.mines} mines found in"], plural(seconds, "second"), None, badge, [], self.result_buttons)
        else:
            safe = level.size * level.size - level.mines
            revealed = sum(1 for squares in self.state.board for square in squares if square.is_revealed and not square.is_mine)
            result_panel(surface, self.board_rect, "Boom!", ["That was a mine."], str(revealed), f"of {safe}", None, ["safe squares revealed"], self.result_buttons)
