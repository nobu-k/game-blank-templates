"""Sudoku on the screen: the grid, the keypad, the clock and the buttons."""

from __future__ import annotations

import functools
from types import ModuleType

import pygame

from games.shared import storage, theme, ui
from games.shared.theme import mix
from games.shared.app import GameApp
from games.sudoku import state as play
from games.sudoku.model import FILLED, GIVEN, HINT, LEVEL_NAMES, LEVELS, NO_SOLUTION, STUCK, WRONG, GameState, Position

BEST_KEY = "sudoku.best"
DIGITS = range(1, 10)
ARROWS = {pygame.K_UP: (-1, 0), pygame.K_DOWN: (1, 0), pygame.K_LEFT: (0, -1), pygame.K_RIGHT: (0, 1)}
DIGIT_KEYS = {**{getattr(pygame, f"K_{digit}"): digit for digit in DIGITS}, **{getattr(pygame, f"K_KP{digit}"): digit for digit in DIGITS}}
ERASE_KEYS = {pygame.K_0, pygame.K_KP0, pygame.K_BACKSPACE, pygame.K_DELETE}
#: How long the grid stays in view after the last digit, before the result shows.
RESULT_DELAY = 0.5
#: The column beside the grid, with the keypad and the buttons.
PANEL = 252
#: Room for two lines of text under the grid.
READOUT = 46


# The grid is dark, so these are made for a dark background, as in the web
# version's sudoku.css.
GIVEN_INK = theme.WHITE
ENTERED_INK = mix(theme.WHITE, theme.BLUE, 0.55)
REVEALED_INK = mix(theme.WHITE, theme.PURPLE, 0.75)
PENCIL_INK = mix(theme.BOARD, theme.WHITE, 0.62)
HOUSE = mix(theme.BOARD, theme.BLUE, 0.17)
SAME = mix(theme.BOARD, theme.BLUE, 0.4)
CHOSEN = mix(theme.BOARD, theme.YELLOW, 0.3)
BOX_LINE = mix(theme.BOARD, theme.WHITE, 0.4)


def count(amount: int, noun: str) -> str:
    return f"{amount} {noun}{'' if amount == 1 else 's'}"


def load_best() -> dict[str, int]:
    """The best times saved earlier, leaving out anything that isn't one."""
    stored = storage.load(BEST_KEY, {})
    best = {}
    if isinstance(stored, dict):
        for level in LEVELS:
            seconds = stored.get(level)
            if isinstance(seconds, int) and not isinstance(seconds, bool) and seconds >= 0:
                best[level] = seconds
    return best


@functools.cache
def italic(size: int) -> pygame.font.Font:
    return pygame.font.SysFont(ui.SANS, size, italic=True)


def same_unit(a, b) -> bool:
    """Whether two cells are in the same row, column or box, by the numbers that
    row_of, col_of or box_of give them. In learning mode those start out as -1,
    which is no row at all, so nothing lights up."""
    return type(a) is int and a == b and 0 <= a < 9


def where(cell: int) -> str:
    position = play.position_of(cell)
    return f"row {position.row + 1}, column {position.col + 1}"


def describe(state: GameState, clashes: set[int]) -> str:
    """The line under the grid: what just happened, or what is in the selected cell."""
    if state.shown is not None:
        return "Here’s the solution. The slanted digits are the ones you didn’t have."
    if state.ended_at is not None:
        return "Solved! Every row, column and box holds 1 to 9."

    notice = state.notice
    if notice is not None:
        if notice.kind == HINT:
            return f"Hint: only {notice.digit} fits in {where(notice.cell)}."
        if notice.kind == WRONG:
            return f"The {state.grid[notice.cell]} in {where(notice.cell)} doesn’t belong there."
        if notice.kind == STUCK:
            return "No empty cell has just one digit that fits. Look for a digit with only one place left in a row, column or box."
        if notice.kind == GIVEN:
            return "That digit came with the puzzle, so it stays."
        if notice.kind == FILLED:
            return "Erase the digit first to pencil in marks."
        if notice.kind == NO_SOLUTION:
            return "The solver found no solution."

    selected = state.selected
    if selected is None:
        return "Pick a cell, then a digit."
    cell = play.cell_at(selected)
    place = f"Row {selected.row + 1}, column {selected.col + 1}"
    digit = state.grid[cell]
    if digit == 0:
        return f"{place}. Pencil is on: digits go in as marks." if state.pencil else f"{place} is empty."
    source = ", from the puzzle" if state.givens[cell] else ""
    clash = f", and it clashes with another {digit}" if cell in clashes else ""
    return f"{place}: {digit}{source}{clash}."


def result_panel(surface: pygame.Surface, over: pygame.Rect, title: str, lines: list[str], score: str, badge: str | None, after: list[str], button: ui.Button) -> pygame.Rect:
    """ui.result_panel with smaller lines under the score, as the web version
    has for a game solved with hints. Returns where the panel went. It stays
    here because its lines sit closer to the button than ui.result_panel's
    notes do."""
    badge_width = ui.text_size(badge, 13, bold=True)[0] + 18 if badge else 0
    score_width = ui.text_size(score, 34, bold=True)[0] + (badge_width + 10 if badge else 0)
    texts = [ui.text_size(title, 22, bold=True)[0], score_width, 220] + [ui.text_size(line, 16)[0] for line in lines] + [ui.text_size(line, 14)[0] for line in after]
    rect = pygame.Rect(0, 0, max(texts) + 64, 60 + 22 * len(lines) + 48 + (20 * len(after) + 6 if after else 0) + 56)
    rect.center = over.center
    pygame.draw.rect(surface, (8, 14, 20), rect.move(0, 8), border_radius=14)
    pygame.draw.rect(surface, theme.CONTROL, rect, border_radius=14)
    y = ui.text(surface, title, 22, theme.TEXT, (rect.centerx, rect.y + 20), "midtop", bold=True).bottom + 4
    for line in lines:
        y = ui.text(surface, line, 16, theme.MUTED, (rect.centerx, y), "midtop").bottom
    score_rect = ui.text(surface, score, 34, theme.TEXT, (rect.centerx - score_width // 2, y + 6), bold=True)
    if badge:
        badge_rect = pygame.Rect(score_rect.right + 10, score_rect.centery - 12, badge_width, 24)
        pygame.draw.rect(surface, theme.YELLOW, badge_rect, border_radius=12)
        ui.text(surface, badge, 13, (74, 50, 0), badge_rect.center, "center", bold=True)
    y = score_rect.bottom + (6 if after else 0)
    for line in after:
        y = ui.text(surface, line, 14, theme.MUTED, (rect.centerx, y), "midtop").bottom
    button.rect = pygame.Rect(0, 0, button.width(), 40)
    button.rect.midtop = (rect.centerx, y + 12)
    button.draw(surface)
    return rect


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        #: Seconds since the game opened. The clock and the result panel go by it.
        self.clock = 0.0
        level = LEVELS[0]
        self.state = play.start_game(level, play.pick_puzzle(level), load_best(), self.clock)
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.result_rect: pygame.Rect | None = None
        #: The left and top edge of each column and row of cells, and their size.
        self.edges: list[int] = []
        self.cell_size = 1
        self.clash_cache: tuple[tuple, set[int]] | None = None
        self.keys = [ui.Button(str(digit), lambda digit=digit: self.enter(digit)) for digit in DIGITS]
        self.pencil_button = ui.Button("Pencil", self.toggle_pencil)
        self.erase_button = ui.Button("Erase", lambda: self.enter(0))
        self.fill_button = ui.Button("Fill marks", self.fill_marks)
        self.hint_button = ui.Button("Hint", self.hint)
        self.level_buttons = [ui.Button(LEVEL_NAMES[each], lambda each=each: self.new_game(each)) for each in LEVELS]
        self.give_up_button = ui.Button("Give up", self.give_up)
        self.new_button = ui.Button("New game", self.new_game)
        self.result_button = ui.Button("New game", self.new_game, primary=True)

    # Actions

    def update_best(self, before: GameState) -> None:
        if self.state.best != before.best:
            storage.save(BEST_KEY, self.state.best)

    def enter(self, digit: int) -> None:
        before = self.state
        self.state = play.enter(self.rules, self.state, digit, self.clock)
        self.update_best(before)

    def hint(self) -> None:
        before = self.state
        self.state = play.hint(self.rules, self.state, self.clock)
        self.update_best(before)

    def toggle_pencil(self) -> None:
        self.state = play.toggle_pencil(self.state)

    def fill_marks(self) -> None:
        self.state = play.fill_marks(self.rules, self.state)

    def give_up(self) -> None:
        self.state = play.give_up(self.rules, self.state, self.clock)

    def new_game(self, level: str | None = None) -> None:
        level = level or self.state.level
        last = self.state.number if level == self.state.level else None
        self.state = play.new_game(self.state, level, play.pick_puzzle(level, last), self.clock)

    def select(self, position: Position) -> None:
        self.state = play.select(self.state, position)

    # What to show

    def is_over(self) -> bool:
        return play.is_over(self.state)

    def result_visible(self) -> bool:
        ended = self.state.ended_at
        return ended is not None and self.state.shown is None and self.clock - ended >= RESULT_DELAY

    def clashes(self) -> set[int]:
        """The cells whose digit clashes, worked out again only when the grid changes."""
        if self.state.shown is not None:
            return set()
        key = tuple(self.state.grid)
        if self.clash_cache is None or self.clash_cache[0] != key:
            self.clash_cache = (key, set(self.rules.conflicts(list(self.state.grid))))
        return self.clash_cache[1]

    def seconds(self) -> int:
        return play.seconds_taken(self.state, self.clock)

    # Input

    def position_at(self, pos: tuple[int, int]) -> Position | None:
        if not self.edges or not self.board_rect.collidepoint(pos):
            return None
        x, y = pos

        def index(value: int, start: int) -> int:
            return max([0] + [line for line, edge in enumerate(self.edges) if value >= start + edge])

        return Position(index(y, self.board_rect.y + 2), index(x, self.board_rect.x + 2))

    def buttons(self) -> list[ui.Button]:
        buttons = [*self.keys, self.pencil_button, self.erase_button, self.fill_button, self.hint_button, *self.level_buttons, self.give_up_button, self.new_button]
        return [self.result_button, *buttons] if self.result_visible() else buttons

    def handle_event(self, event: pygame.event.Event) -> None:
        if any(button.handle(event) for button in self.buttons()):
            return
        if event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            if self.result_visible() and self.result_rect and self.result_rect.collidepoint(event.pos):
                return
            position = self.position_at(event.pos)
            if position is not None:
                self.select(position)
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.mod & (pygame.KMOD_CTRL | pygame.KMOD_META | pygame.KMOD_ALT):
            return
        if event.key in ARROWS:
            rows, cols = ARROWS[event.key]
            self.state = play.move(self.state, rows, cols)
        elif event.key in DIGIT_KEYS:
            self.enter(DIGIT_KEYS[event.key])
        elif event.key in ERASE_KEYS:
            self.enter(0)
        elif event.key == pygame.K_n:
            self.toggle_pencil()

    def update(self, seconds: float) -> None:
        self.clock += seconds

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        state = self.state
        best = state.best.get(state.level)
        showing = state.shown if state.shown is not None else state.grid
        stats = [
            ("Time", play.format_time(self.seconds())),
            ("Best", "–" if best is None else play.format_time(best)),
            ("Left", str(sum(1 for digit in showing if digit == 0))),
        ]

        # The grid gets whatever room the header, the readout and the column beside it leave.
        top = rect.y + 66 + 24
        side = min(rect.bottom - top - 10 - 8 - READOUT, rect.width - 20 - 24 - PANEL, 640)
        self.cell_size = cell = max(12, (side - 4 - 12) // 9)
        # One pixel between cells, three between boxes.
        self.edges = [index * cell + index + index // 3 * 2 for index in range(9)]
        inner = 9 * cell + 12
        width = inner + 4 + 20 + 24 + PANEL
        self.board_rect = pygame.Rect(rect.centerx - width // 2 + 10, top, inner + 4, inner + 4)
        frame = self.board_rect.inflate(20, 20)

        ui.header(surface, pygame.Rect(frame.x, rect.y, width, 66), "Sudoku", stats)
        ui.board_frame(surface, self.board_rect)
        clashes = self.clashes()
        self.draw_grid(surface, showing, clashes)
        ui.text(surface, describe(state, clashes), 16, theme.MUTED, (frame.x, frame.bottom + 8), wrap=frame.width)
        self.draw_panel(surface, pygame.Rect(frame.right + 24, frame.y, PANEL, frame.height + 8 + READOUT), showing)

        self.result_rect = None
        if self.result_visible():
            seconds = play.seconds_taken(state, state.ended_at or 0)
            badge = "New best" if state.is_record else None
            after = [f"With {count(state.hints, 'hint')}, so it", "doesn’t count for Best."] if state.hints > 0 else []
            lines = [f"{LEVEL_NAMES[state.level]} puzzle, in"]
            self.result_rect = result_panel(surface, self.board_rect, "Solved!", lines, play.format_time(seconds), badge, after, self.result_button)

    def cell_rect(self, cell: int) -> pygame.Rect:
        row, col = divmod(cell, 9)
        left, top = self.board_rect.x + 2, self.board_rect.y + 2
        return pygame.Rect(left + self.edges[col], top + self.edges[row], self.cell_size, self.cell_size)

    def draw_grid(self, surface: pygame.Surface, showing: list[int], clashes: set[int]) -> None:
        state = self.state
        rules = self.rules
        played = state.grid if state.shown is not None else None
        cell_size = self.cell_size
        inner = 9 * cell_size + 12
        pygame.draw.rect(surface, BOX_LINE, self.board_rect, border_radius=4)
        for box in range(9):
            first = self.cell_rect(box // 3 * 27 + box % 3 * 3)
            last = self.cell_rect(box // 3 * 27 + box % 3 * 3 + 20)
            pygame.draw.rect(surface, theme.BOARD_LINE, first.union(last))

        chosen = play.cell_at(state.selected) if state.selected is not None else None
        chosen_digit = showing[chosen] if chosen is not None else 0
        if chosen is not None:
            chosen_units = (rules.row_of(chosen), rules.col_of(chosen), rules.box_of(chosen))

        def is_in_house(cell: int) -> bool:
            if chosen is None:
                return False
            units = (rules.row_of(cell), rules.col_of(cell), rules.box_of(cell))
            return any(same_unit(unit, other) for unit, other in zip(units, chosen_units))

        number_size = round(inner * 0.064)
        mark_size = max(8, round(inner * 0.026))
        outline = max(2, min(3, round(inner * 0.006)))
        corner = round(inner * 0.028)
        for cell in range(81):
            rect = self.cell_rect(cell)
            digit = showing[cell]
            if cell == chosen:
                fill = CHOSEN
            elif digit != 0 and digit == chosen_digit:
                fill = SAME
            elif is_in_house(cell):
                fill = HOUSE
            else:
                fill = theme.BOARD
            pygame.draw.rect(surface, fill, rect)
            if cell == chosen:
                pygame.draw.rect(surface, theme.YELLOW, rect, width=outline)

            if digit != 0:
                if played is not None and played[cell] != digit:
                    image = italic(number_size).render(str(digit), True, REVEALED_INK)
                    surface.blit(image, image.get_rect(center=rect.center))
                else:
                    color = theme.RED if cell in clashes else GIVEN_INK if state.givens[cell] else ENTERED_INK
                    ui.text(surface, str(digit), number_size, color, rect.center, "center", bold=True)
            else:
                marks = state.marks[cell]
                third = (cell_size - 4) / 3
                for mark in DIGITS:
                    if mark in marks:
                        spot = (rect.x + 2 + third * ((mark - 1) % 3 + 0.5), rect.y + 2 + third * ((mark - 1) // 3 + 0.5))
                        color = theme.YELLOW if mark == chosen_digit else PENCIL_INK
                        ui.text(surface, str(mark), mark_size, color, (round(spot[0]), round(spot[1])), "center", bold=True)
            if cell in clashes:
                # A red corner, so a clash shows by more than its color.
                pygame.draw.polygon(surface, theme.RED, [(rect.right - corner, rect.y), (rect.right, rect.y), (rect.right, rect.y + corner)])

    def draw_panel(self, surface: pygame.Surface, panel: pygame.Rect, showing: list[int]) -> None:
        """The keypad and the tools at the top of the column, the level and the game buttons at its bottom."""
        state = self.state
        over = self.is_over()
        key_width = (panel.width - 16) // 3
        for index, key in enumerate(self.keys):
            key.rect = pygame.Rect(panel.x + index % 3 * (key_width + 8), panel.y + index // 3 * 60, key_width, 52)
            key.enabled = not over
            self.draw_key(surface, key, index + 1, sum(1 for digit in showing if digit == index + 1) >= 9)

        half = (panel.width - 8) // 2
        tools = [self.pencil_button, self.erase_button, self.fill_button, self.hint_button]
        for index, button in enumerate(tools):
            button.rect = pygame.Rect(panel.x + index % 2 * (half + 8), panel.y + 3 * 60 - 8 + 16 + index // 2 * 48, half, 40)
            button.enabled = not over
        self.pencil_button.selected = state.pencil
        for button in tools:
            button.draw(surface)

        actions_y = panel.bottom - 40
        levels_y = actions_y - 12 - 40
        ui.text(surface, "Level", 16, theme.MUTED, (panel.x, levels_y - 6), "bottomleft")
        third = (panel.width - 12) // 3
        for index, (button, level) in enumerate(zip(self.level_buttons, LEVELS)):
            button.rect = pygame.Rect(panel.x + index * (third + 6), levels_y, third, 40)
            button.selected = level == state.level
            button.draw(surface)
        self.give_up_button.rect = pygame.Rect(panel.x, actions_y, half, 40)
        self.give_up_button.enabled = not over
        self.new_button.rect = pygame.Rect(panel.x + half + 8, actions_y, half, 40)
        self.give_up_button.draw(surface)
        self.new_button.draw(surface)

    def draw_key(self, surface: pygame.Surface, key: ui.Button, digit: int, is_complete: bool) -> None:
        """A digit of the keypad. With the pencil on, it looks like a pencil mark:
        small, in a corner. A digit that is all placed fades, but still works."""
        rect = key.rect
        hovered = key.enabled and rect.collidepoint(pygame.mouse.get_pos())
        fill, edge, ink = theme.CONTROL, theme.ACCENT if hovered else theme.CONTROL_EDGE, theme.TEXT
        if not key.enabled:
            fill, edge, ink = theme.PAGE, theme.CONTROL_EDGE, theme.CONTROL_EDGE
        pygame.draw.rect(surface, fill, rect, border_radius=10)
        pygame.draw.rect(surface, edge, rect, width=1, border_radius=10)
        if self.state.pencil:
            ui.text(surface, str(digit), 15, ink if not key.enabled else theme.MUTED, (rect.x + 7, rect.y + 4), bold=True)
        elif is_complete and key.enabled:
            ui.text(surface, str(digit), 24, theme.MUTED, rect.center, "center")
        else:
            ui.text(surface, str(digit), 24, ink, rect.center, "center", bold=True)
