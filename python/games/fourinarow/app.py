"""Four in a Row on the screen: the board, the tally, the choices and the computer.
Every rule comes from self.rules, so this runs on a learner's functions too."""

from __future__ import annotations

import math
from types import ModuleType

import pygame

from games.fourinarow import saved
from games.fourinarow import state as play
from games.fourinarow.describe import line_name
from games.fourinarow.model import COLS, LEVELS, ROWS, Cell
from games.fourinarow.shapes import COLORS, blit_disc
from games.shared import theme, ui
from games.shared.theme import approach, ease_out, mix
from games.shared.app import GameApp

#: How long the computer seems to think, in seconds.
COMPUTER_DELAY = 0.5
#: How long the line shows before the result covers the middle.
RESULT_DELAY = 1.0
LEVEL_NAMES = {"easy": "Easy", "medium": "Medium", "hard": "Hard"}
DISC_NAMES = {"red": "Red", "yellow": "Yellow"}
ENTER = (pygame.K_RETURN, pygame.K_KP_ENTER, pygame.K_SPACE)
SPACE = theme.BOARD_LINE
SPACE_HOVER = (47, 71, 91)
NUMBER = (169, 188, 203)
#: Between spaces, and the board's widest width, as in the web version.
GAP = 7
MAX_WIDTH = 650
MIDDLE = COLS // 2


def ease_in_circle(t: float) -> float:
    t = max(0.0, min(t, 1.0))
    return 1 - math.sqrt(1 - t * t)


def ease_out_circle(t: float) -> float:
    t = max(0.0, min(t, 1.0))
    return math.sqrt(1 - (t - 1) ** 2)


def fall_height(age: float, row: int, drop: float, size: float) -> float:
    """How far above its space a new disc is, age seconds after it was
    dropped: it falls faster and faster from drop pixels up, and bounces."""
    duration = 0.18 + row * 0.045
    t = age / duration
    if t >= 1:
        return 0.0
    if t < 0.72:
        return drop * (1 - ease_in_circle(t / 0.72))
    bounce = 0.08 * size
    if t < 0.86:
        return bounce * ease_out_circle((t - 0.72) / 0.14)
    return bounce * (1 - ease_in_circle((t - 0.86) / 0.14))


def row_number(value) -> int | None:
    """value if it's a row on the board, else None."""
    return value if isinstance(value, int) and not isinstance(value, bool) and 0 <= value < ROWS else None


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        players, level = saved.load_options()
        self.state = play.start_game(players, level, saved.load_tally())
        #: The column picked with the keyboard, or None while the mouse is used.
        self.cursor: int | None = None
        self.hovered: int | None = None
        #: The board the computer is thinking about, the column it picked, and for how long.
        self.plan_for: tuple | None = None
        self.plan: int | None = None
        self.thinking = 0.0
        #: The board on which the computer found no column to play, if any.
        self.stuck_on: tuple | None = None
        # Animations: how long ago each disc was dropped or lit up, and the fades.
        self.seen: dict[Cell, str] = {}
        self.disc_ages: dict[Cell, float] = {}
        self.lit_ages: dict[Cell, float] = {}
        self.hover_fade = [0.0] * COLS
        self.ghost_fade = [0.0] * COLS
        self.numbers_fade = 0.0
        self.won_for = 0.0
        self.over_for = 0.0
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.player_buttons = [self.players_button(count) for count in (1, 2)]
        self.level_buttons = [self.level_button(level) for level in LEVELS]
        self.new_button = ui.Button("New game", self.new_game)
        self.again_button = ui.Button("Play again", self.new_game, primary=True)

    # Actions

    def players_button(self, count: int) -> ui.Button:
        return ui.Choice(str(count), lambda: self.choose_players(count))

    def level_button(self, level: str) -> ui.Button:
        return ui.Choice(LEVEL_NAMES[level], lambda: self.choose_level(level))

    def choose_players(self, players: int) -> None:
        self.state = play.choose_players(self.state, players)
        saved.save_options(self.state.players, self.state.level)

    def choose_level(self, level: str) -> None:
        self.state = play.choose_level(self.state, level)
        saved.save_options(self.state.players, self.state.level)

    def new_game(self) -> None:
        self.state = play.new_game(self.state)

    def drop(self, col: int) -> None:
        before = self.state
        self.state = play.drop(self.rules, self.state, col)
        if self.state.tally != before.tally:
            saved.save_tally(self.state.tally)

    # What the board says

    @property
    def board(self):
        return self.state.board

    def winner(self):
        return self.rules.winner(self.board)

    def is_over(self) -> bool:
        return play.is_over(self.rules, self.board)

    def is_computers_turn(self) -> bool:
        return self.state.players == 1 and not self.is_over() and self.rules.next_disc(self.board) == "yellow"

    def next_disc(self):
        """The disc a click drops now, or None while clicks do nothing."""
        if self.is_over() or self.is_computers_turn():
            return None
        return self.rules.next_disc(self.board)

    def landings(self) -> list[int | None]:
        """The row where a disc dropped into each column lands, or None."""
        rows = []
        for col in range(COLS):
            row = row_number(self.rules.lowest_empty_row(self.board, col))
            rows.append(row if row is not None and self.board[row][col] is None else None)
        return rows

    def winning_cells(self) -> list[Cell]:
        won = self.winner()
        cells = getattr(won, "cells", None)
        return [Cell(*cell) for cell in cells] if isinstance(cells, (list, tuple)) else []

    def lit(self) -> set[Cell]:
        """The four that won, or before that any four in a row: in learning
        mode, they light up a step before they win."""
        if self.winner() is None:
            return play.lit_cells(self.rules, self.board)
        return set(self.winning_cells())

    def result_shows(self) -> bool:
        return self.is_over() and self.over_for > RESULT_DELAY

    def name_of(self, disc: str) -> str:
        """"You" and "The computer" with 1 player, "Red" and "Yellow" with 2."""
        if self.state.players == 2:
            return DISC_NAMES.get(disc, str(disc))
        return "You" if disc == "red" else "The computer"

    def title(self) -> str:
        won = self.winner()
        if won is None:
            return "It’s a draw"
        if self.state.players == 2:
            return f"{DISC_NAMES.get(won.disc, str(won.disc))} wins!"
        return "You win!" if won.disc == "red" else "The computer wins"

    def how(self) -> str:
        if self.winner() is None:
            return "Nobody got four in a row."
        return f"Four {line_name(self.winning_cells())}."

    def describe_turn(self) -> str:
        if self.is_over():
            title = self.title()
            return f"{title}{'' if title.endswith('!') else '.'} {self.how()}"
        if self.is_computers_turn():
            if self.stuck_on != self.frozen_board():
                return "The computer is thinking…"
            if len(self.rules.valid_columns(self.board)) == 0:
                return "The computer can’t find a free column."
            return "The computer can’t decide where to play."
        last = self.state.last_move
        if last is None:
            if self.state.players == 1:
                return "You play red, the round discs. Pick a column."
            return "Red begins, with round discs. Yellow plays the square ones."
        said = f"{self.name_of(last.disc)} dropped a disc into column {last.col + 1}."
        if self.state.players == 1:
            return said
        return f"{said} {DISC_NAMES.get(self.rules.next_disc(self.board), '')}’s turn."

    def readout(self) -> str:
        focused = ""
        if self.cursor is not None and self.next_disc() is not None:
            full = self.landings()[self.cursor] is None
            focused = f"Column {self.cursor + 1}{' is full' if full else ''}. "
        return focused + self.describe_turn()

    def frozen_board(self) -> tuple:
        return tuple(tuple(row) for row in self.board)

    # Input

    def column_at(self, pos) -> int | None:
        if not self.board_rect.collidepoint(pos):
            return None
        col = int((pos[0] - self.board_rect.x) * COLS / self.board_rect.width)
        return max(0, min(col, COLS - 1))

    def try_drop(self, col: int) -> None:
        if self.next_disc() is not None:
            self.drop(col)

    def handle_event(self, event: pygame.event.Event) -> None:
        buttons = [*self.player_buttons, self.new_button]
        if self.state.players == 1:
            buttons += self.level_buttons
        if self.result_shows():
            buttons.append(self.again_button)
        if event.type == pygame.MOUSEBUTTONDOWN and not self.board_rect.collidepoint(event.pos):
            self.cursor = None
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.MOUSEMOTION:
            self.hovered = self.column_at(event.pos)
            if self.board_rect.collidepoint(event.pos):
                self.cursor = None
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            if self.result_shows():
                return
            col = self.column_at(event.pos)
            if col is not None:
                self.try_drop(col)
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.key in (pygame.K_LEFT, pygame.K_RIGHT):
            step = -1 if event.key == pygame.K_LEFT else 1
            self.cursor = MIDDLE if self.cursor is None else max(0, min(self.cursor + step, COLS - 1))
        elif event.key in (pygame.K_HOME, pygame.K_END):
            self.cursor = 0 if event.key == pygame.K_HOME else COLS - 1
        elif event.key in ENTER:
            if self.result_shows():
                self.new_game()
            elif self.cursor is None:
                self.cursor = MIDDLE
            else:
                self.try_drop(self.cursor)
        elif event.unicode and event.unicode in "1234567":
            self.cursor = int(event.unicode) - 1
            self.try_drop(self.cursor)
        elif event.key == pygame.K_n:
            self.new_game()

    # Time

    def update(self, seconds: float) -> None:
        discs = {Cell(col, row): disc for row, cells in enumerate(self.board) for col, disc in enumerate(cells) if disc is not None}
        for cell in list(self.disc_ages):
            if cell not in discs:
                del self.disc_ages[cell]
        for cell, disc in discs.items():
            if self.seen.get(cell) != disc:
                self.disc_ages[cell] = 0.0
            else:
                self.disc_ages[cell] = self.disc_ages.get(cell, 1.0) + seconds
        self.seen = discs

        self.lit_ages = {cell: self.lit_ages.get(cell, -seconds) + seconds for cell in self.lit()}
        self.won_for = self.won_for + seconds if self.winner() is not None else 0.0
        self.over_for = self.over_for + seconds if self.is_over() else 0.0

        playable = self.next_disc() is not None
        landings = self.landings()
        for col in range(COLS):
            open_column = landings[col] is not None
            hover = playable and open_column and col == self.hovered and self.cursor is None
            ghost = playable and open_column and col == (self.cursor if self.cursor is not None else self.hovered)
            self.hover_fade[col] = approach(self.hover_fade[col], 1.0 if hover else 0.0, seconds / 0.16)
            self.ghost_fade[col] = approach(self.ghost_fade[col], 1.0 if ghost else 0.0, seconds / 0.12)
        shown = playable and self.cursor is not None
        self.numbers_fade = approach(self.numbers_fade, 1.0 if shown else 0.0, seconds / 0.12)

        self.think(seconds)

    def think(self, seconds: float) -> None:
        """The computer works out its column at once, so that an error in a step
        shows straight away, and plays it a moment later."""
        if not self.is_computers_turn():
            self.plan_for = None
            return
        board = self.frozen_board()
        if self.plan_for != board:
            self.plan_for = board
            self.plan = play.computer_move(self.rules, self.board, self.state.level)
            self.thinking = 0.0
        self.thinking += seconds
        if self.thinking < COMPUTER_DELAY or self.stuck_on == board:
            return
        col = self.plan
        if isinstance(col, int) and 0 <= col < COLS:
            before = self.state
            self.drop(col)
            if self.state is not before:
                return
        self.stuck_on = board

    # Drawing

    def column_rect(self, col: int) -> pygame.Rect:
        """A column, gaps included: a click anywhere in it drops a disc there."""
        left = self.board_rect.x + round(col * self.board_rect.width / COLS)
        right = self.board_rect.x + round((col + 1) * self.board_rect.width / COLS)
        return pygame.Rect(left, self.board_rect.y, right - left, self.board_rect.height)

    def space_rect(self, col: int, row: int) -> pygame.Rect:
        width = self.board_rect.width / COLS
        height = (self.board_rect.height - (ROWS - 1) * GAP) / ROWS
        x = self.board_rect.x + col * width + GAP / 2
        y = self.board_rect.y + row * (height + GAP)
        return pygame.Rect(round(x), round(y), round(x + width - GAP) - round(x), round(y + height) - round(y))

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        players = self.state.players
        score = self.state.tally[play.opponent_of(players, self.state.level)]
        stats = [
            ui.Stat("Wins" if players == 1 else "Red wins", str(score.red), icon=disc_icon("red")),
            ui.Stat("Losses" if players == 1 else "Yellow wins", str(score.yellow), icon=disc_icon("yellow")),
            ui.Stat("Draws", str(score.draws)),
        ]
        # The board gets whatever room the header, the readout and the controls leave.
        below = 10 + 52 + 40 + 12 + 40
        room = rect.bottom - (rect.y + 66 + 14 + 10) - below
        width = round(max(280, min(MAX_WIDTH, rect.width - 20, room * COLS / ROWS)))
        column = pygame.Rect(0, rect.y, max(width + 20, 480), rect.height)
        column.centerx = rect.centerx
        top = ui.header(surface, column, "Four in a Row", stats) + 14
        self.board_rect = pygame.Rect(0, top + 10, width, round(width * ROWS / COLS))
        self.board_rect.centerx = column.centerx
        ui.board_frame(surface, self.board_rect)
        if self.cursor is not None:
            pygame.draw.rect(surface, theme.ACCENT, self.board_rect.inflate(32, 32), width=3, border_radius=19)
        self.draw_board(surface)

        ui.text(surface, self.readout(), 16, theme.MUTED, (column.x, self.board_rect.bottom + 22))
        self.draw_controls(surface, column, self.board_rect.bottom + 52)

        if self.result_shows():
            ui.result_panel(surface, self.board_rect, self.title(), [self.how()], None, None, self.again_button)

    def draw_board(self, surface: pygame.Surface) -> None:
        board = self.board
        lit = self.lit_ages
        next_disc = self.next_disc()
        has_winner = self.winner() is not None
        landings = self.landings()
        fade = 1 - 0.7 * min(1.0, self.won_for / 0.3) if has_winner else 1.0
        falling = []
        for col in range(COLS):
            for row in range(ROWS):
                rect = self.space_rect(col, row)
                cell = Cell(col, row)
                disc = board[row][col]
                background = mix(SPACE, SPACE_HOVER, self.hover_fade[col])
                face = rect
                if cell in lit and disc in COLORS:
                    grow = ease_out(lit[cell] / 0.32)
                    background = mix(background, mix(background, COLORS[disc][0], 0.45), grow)
                    scale = 0.88 + 0.12 * grow
                    face = pygame.Rect(0, 0, round(rect.width * scale), round(rect.height * scale))
                    face.center = rect.center
                pygame.draw.rect(surface, background, face, border_radius=round(min(face.size) * 0.22))
                size = min(rect.size)
                if disc in COLORS:
                    opacity = fade if has_winner and cell not in lit else 1.0
                    height = fall_height(self.disc_ages.get(cell, 1.0), row, (row + 1) * (rect.height + GAP), rect.height)
                    if height > 0:
                        falling.append((col, disc, (rect.centerx, rect.centery - height), size, cell in lit))
                    else:
                        blit_disc(surface, disc, rect.center, size, opacity, lit=cell in lit)
                elif row == landings[col] and next_disc in COLORS:
                    blit_disc(surface, next_disc, rect.center, size, 0.4 * self.ghost_fade[col])
                if row == landings[col] and self.numbers_fade > 0:
                    color = mix(background, NUMBER, self.numbers_fade)
                    ui.text(surface, str(col + 1), 17, color, rect.center, "center", bold=True)
        # New discs fall from above the board, so they show only inside their column.
        for col, disc, center, size, is_lit in falling:
            surface.set_clip(self.column_rect(col).inflate(4, 4).clip(self.board_rect.inflate(4, 4)))
            blit_disc(surface, disc, center, size, lit=is_lit)
            surface.set_clip(None)
        if self.cursor is not None:
            pygame.draw.rect(surface, theme.WHITE, self.column_rect(self.cursor).inflate(2, 2), width=3, border_radius=12)

    def draw_controls(self, surface: pygame.Surface, column: pygame.Rect, y: int) -> None:
        ui.choice_row(surface, "Players", self.player_buttons, column.x, y, selected=self.state.players - 1)
        level = LEVELS.index(self.state.level)
        ui.choice_row(surface, "Level", self.level_buttons, column.right, y, selected=level, enabled=self.state.players == 1, align="right")

        ui.layout_row([self.new_button], column.right, y + 52, align="right")
        self.new_button.draw(surface)


def disc_icon(disc: str):
    """Draws a small disc in front of a label in the header, as in the web version."""
    return lambda surface, center, size: blit_disc(surface, disc, center, size)
