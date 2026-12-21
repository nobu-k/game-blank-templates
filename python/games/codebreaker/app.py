"""Code Breaker on the screen: the board, the numbers, the colors to pick and the buttons.
Every rule comes from self.rules, so this runs on a learner's functions too."""

from __future__ import annotations

import functools
import math
from types import ModuleType

import pygame

from games.codebreaker import saved
from games.codebreaker import state as play
from games.codebreaker.model import CODE_LENGTH, COLORS, MAX_GUESSES
from games.codebreaker.pegs import WHITE, back_image, color_name, describe_code, draw_peg, lock_image
from games.shared import theme, ui
from games.shared.theme import ease_out_cubic, mix
from games.shared.app import GameApp

#: Keys 1 to 6, on the top row or the number pad, pick colors 0 to 5.
DIGITS = {
    **{getattr(pygame, f"K_{number + 1}"): number for number in range(COLORS)},
    **{getattr(pygame, f"K_KP{number + 1}"): number for number in range(COLORS)},
}
BACK_KEYS = (pygame.K_BACKSPACE, pygame.K_DELETE)
CHECK_KEYS = (pygame.K_RETURN, pygame.K_KP_ENTER)

# The board's own colors: translucent white and black over the dark board, as in the web version.
BLACK = (0, 0, 0)
CURRENT_ROW = mix(theme.BOARD, theme.WHITE, 0.08)
HOLE = mix(theme.BOARD, BLACK, 0.3)
HOLE_CURRENT = mix(CURRENT_ROW, BLACK, 0.2)
ROW_NUMBER = mix(theme.BOARD, theme.WHITE, 0.4)
LOCK = mix(theme.BOARD, theme.WHITE, 0.5)
COVER_MARK = mix(theme.BOARD_LINE, theme.WHITE, 0.45)
COVER_SHADE = mix(theme.BOARD_LINE, BLACK, 0.25)

#: The board is as wide as the web version's, and its rows as tall as fit, within these.
WIDTH = 432
SMALLEST_ROW, LARGEST_ROW = 26, 44
#: How much room the readout, the colors and the buttons take under the board.
BELOW_BOARD = 204
#: The buttons to pick colors with are this tall, with room for the key's number.
PALETTE_HEIGHT = 48

# How long things take to show, in seconds.
POP_SECONDS = 0.18
MARK_SECONDS = 0.24
MARK_DELAY = 0.09
REVEAL_SECONDS = 0.32
REVEAL_DELAY = 0.11
PULSE_SECONDS = 0.9
RESULT_DELAY = 0.5


def guesses(amount: int) -> str:
    return "1 guess" if amount == 1 else f"{amount} guesses"


def marker_count(value) -> int:
    """A count the screen can draw: a whole number from 0 to CODE_LENGTH."""
    if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
        return 0
    return max(0, min(math.floor(value), CODE_LENGTH))


def marker_kinds(answer) -> list[str]:
    """A dot for each peg in the right place, then a ring for each one in the wrong place."""
    right = marker_count(getattr(answer, "right_place", 0))
    wrong = min(marker_count(getattr(answer, "wrong_place", 0)), CODE_LENGTH - right)
    return ["right" if index < right else "wrong" if index < right + wrong else "none" for index in range(CODE_LENGTH)]


def progress(age: float, seconds: float) -> float:
    return max(0.0, min(1.0, age / seconds))


def overshoot(t: float) -> float:
    """Goes from 0 a little past 1 and back, like the web version's pop."""
    return 1 + 2.2 * (t - 1) ** 3 + 1.2 * (t - 1) ** 2


class Marker:
    """A marker in the readout: 'right' for a dot, 'wrong' for a ring."""

    def __init__(self, kind: str) -> None:
        self.kind = kind

    def __eq__(self, other) -> bool:
        return isinstance(other, Marker) and other.kind == self.kind

    def __repr__(self) -> str:
        return "●" if self.kind == "right" else "○"


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state = play.start_game(play.new_code(rules), saved.load_best())
        self.show_possible = saved.load_show_possible()
        #: Every code there is, made the first time the Possible number shows.
        self.codes: list | None = None
        self.possible: tuple[tuple[int, int], int] | None = None
        #: Seconds since the game opened, and when each peg and each row's markers appeared.
        self.clock = 0.0
        self.peg_born: dict[tuple, float] = {}
        self.marks_born: dict[tuple[int, int], float] = {}
        self.revealed_at: float | None = None
        self.over_for = 0.0
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.pick_buttons = [ui.Button("", functools.partial(self.add, color)) for color in range(COLORS)]
        self.back_button = ui.Button("", self.remove)
        self.check_button = ui.Button("Check", self.check, primary=True)
        self.hide_button = ui.Button("Hide", functools.partial(self.choose_show_possible, False))
        self.show_button = ui.Button("Show", functools.partial(self.choose_show_possible, True))
        self.give_up_button = ui.Button("Give up", self.give_up)
        self.new_button = ui.Button("New game", self.new_game)
        self.result_button = ui.Button("New game", self.new_game, primary=True)

    # Actions

    def add(self, color: int) -> None:
        self.state = play.add(self.rules, self.state, color)

    def remove(self) -> None:
        self.state = play.remove(self.rules, self.state)

    def check(self) -> None:
        before = self.state.best
        self.state = play.check(self.rules, self.state)
        if self.state.best != before:
            saved.save_best(self.state.best)

    def give_up(self) -> None:
        self.state = play.give_up(self.state)

    def new_game(self) -> None:
        self.state = play.new_game(self.state, play.new_code(self.rules))

    def choose_show_possible(self, show: bool) -> None:
        self.show_possible = show
        saved.save_show_possible(show)

    # What the screen shows

    def is_playing(self) -> bool:
        return self.state.status == "playing"

    def result_shows(self) -> bool:
        return not self.is_playing() and self.over_for > RESULT_DELAY

    def possible_count(self) -> int:
        """How many codes fit every answer so far."""
        if self.codes is None:
            self.codes = self.rules.all_codes(CODE_LENGTH, COLORS)
        key = (self.state.round, len(self.state.history))
        if self.possible is None or self.possible[0] != key:
            self.possible = (key, len(self.rules.still_possible(self.codes, list(self.state.history))))
        return self.possible[1]

    def readout(self) -> list:
        """The line under the board: what just happened, or what to do next.
        Text, with a Marker where a dot or a ring goes."""
        state = self.state
        history = state.history
        if state.status == "won":
            return [f"Cracked in {guesses(len(history))}!"]
        if state.status == "lost":
            return ["Out of guesses. That was the code."]
        if state.status == "gave_up":
            return ["That was the code. Try another one!"]
        if state.guess:
            names = describe_code(state.guess)
            picked = names[0].upper() + names[1:]
            if self.rules.is_complete(state.guess):
                return [f"{picked}: press Check."]
            left = CODE_LENGTH - len(state.guess)
            return [f"{picked}: {left} more to pick."] if left > 0 else [f"{picked}."]
        if not history:
            return [f"Pick {CODE_LENGTH} colors, then press Check."]
        answer = history[-1].answer
        right = marker_count(getattr(answer, "right_place", 0))
        wrong = marker_count(getattr(answer, "wrong_place", 0))
        if right + wrong == 0:
            return [f"Guess {len(history)}: none of these colors is in the code."]
        return [f"Guess {len(history)}: ", Marker("right"), f" {right} right place, ", Marker("wrong"), f" {wrong} wrong place"]

    def readout_text(self) -> str:
        return "".join(str(piece) if isinstance(piece, str) else repr(piece) for piece in self.readout())

    # Input

    def buttons(self) -> list[ui.Button]:
        buttons = [*self.pick_buttons, self.back_button, self.check_button, self.hide_button, self.show_button,
                   self.give_up_button, self.new_button]
        return [*buttons, self.result_button] if self.result_shows() else buttons

    def handle_event(self, event: pygame.event.Event) -> None:
        if any(button.handle(event) for button in self.buttons()):
            return
        if event.type == pygame.KEYDOWN and not event.mod & (pygame.KMOD_CTRL | pygame.KMOD_ALT | pygame.KMOD_META):
            if event.key in DIGITS:
                self.add(DIGITS[event.key])
            elif event.key in BACK_KEYS:
                self.remove()
            elif event.key in CHECK_KEYS:
                self.check()

    # Animation

    def rows(self) -> list[list]:
        """The pegs in each row: the checked guesses, then the one being made."""
        rows = [list(turn.guess)[:CODE_LENGTH] for turn in self.state.history][:MAX_GUESSES]
        if self.is_playing() and len(rows) < MAX_GUESSES:
            rows.append(list(self.state.guess)[:CODE_LENGTH])
        return rows

    def update(self, seconds: float) -> None:
        self.clock += seconds
        state = self.state
        pegs = {}
        for row, colors in enumerate(self.rows()):
            for index, color in enumerate(colors):
                key = (state.round, row, index, repr(color))
                pegs[key] = self.peg_born.get(key, self.clock)
        self.peg_born = pegs
        self.marks_born = {(state.round, row): self.marks_born.get((state.round, row), self.clock) for row in range(len(state.history))}
        if self.is_playing():
            self.revealed_at = None
        elif self.revealed_at is None:
            self.revealed_at = self.clock
        self.over_for = 0.0 if self.is_playing() else self.over_for + seconds

    def age(self, born: float | None) -> float:
        return math.inf if born is None else self.clock - born

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        state = self.state
        stats = [ui.Stat("Guesses", str(len(state.history)), suffix=f"/{MAX_GUESSES}"), ui.Stat("Best", str(state.best) if state.best else "–")]
        if self.show_possible:
            stats.append(ui.Stat("Possible", f"{self.possible_count():,}"))
        column = pygame.Rect(0, 0, min(rect.width, WIDTH), rect.height)
        column.midtop = rect.midtop
        top = ui.header(surface, column, "Code Breaker", stats) + 14

        # The board: the code on top, and a row for every guess. Rows get the height that is left.
        row = max(SMALLEST_ROW, min(LARGEST_ROW, (rect.bottom - BELOW_BOARD - 10 - (top + 10)) / 11.385))
        gap = row * 0.22
        self.board_rect = pygame.Rect(column.x + 10, top + 10, column.width - 20, round(11 * row + 1.75 * gap))
        ui.board_frame(surface, self.board_rect)
        frame = self.board_rect.inflate(20, 20)
        self.draw_board(surface, row)

        self.draw_readout(surface, frame.x, frame.bottom + 12)
        palette_y = frame.bottom + 49
        self.draw_palette(surface, column, palette_y)

        controls_y = palette_y + PALETTE_HEIGHT + 14
        label = ui.text(surface, "Possible codes", 16, theme.MUTED, (frame.x, controls_y + 20), "midleft")
        self.hide_button.selected = not self.show_possible
        self.show_button.selected = self.show_possible
        ui.layout_row([self.hide_button, self.show_button], label.right + 12, controls_y, gap=6)
        self.give_up_button.enabled = self.is_playing()
        ui.layout_row([self.give_up_button, self.new_button], frame.x, controls_y + 52)
        for button in [self.hide_button, self.show_button, self.give_up_button, self.new_button]:
            button.draw(surface)

        if self.result_shows():
            self.draw_result(surface)

    def draw_board(self, surface: pygame.Surface, row: float) -> None:
        state = self.state
        board = self.board_rect
        peg = row * 0.8
        gap = row * 0.22
        size = round(peg)
        # Columns: the row number, four pegs and the markers, centered on the board.
        width = 20 + 5 * peg + 7.5 * gap
        left = board.centerx - width / 2
        number_right = left + gap + 20

        def column_x(index: int) -> float:
            return number_right + gap + index * (peg + gap) + peg / 2

        # The hidden code, behind a lock until the game ends.
        revealed = not self.is_playing()
        middle = board.y + (row - 1) / 2
        lock = lock_image(revealed, theme.YELLOW if revealed else LOCK, 18)
        surface.blit(lock, lock.get_rect(midright=(round(number_right), round(middle))))
        for index in range(CODE_LENGTH):
            center = (column_x(index), middle)
            code = state.code
            if revealed and index < len(code):
                t = ease_out_cubic(progress(self.age(self.revealed_at) - index * REVEAL_DELAY, REVEAL_SECONDS))
                draw_peg(surface, code[index], center, size, scale=(math.sin(t * math.pi / 2), 1.0))
            else:
                self.draw_cover(surface, center, size)
        line_y = round(board.y + row + gap - 1)
        pygame.draw.line(surface, theme.BOARD_LINE, (round(left), line_y), (round(left + width), line_y))

        rows = self.rows()
        current = len(state.history) if self.is_playing() else -1
        top = board.y + row + 1.75 * gap
        for number in range(MAX_GUESSES):
            row_top = top + number * row
            center_y = row_top + row / 2
            is_current = number == current
            background = CURRENT_ROW if is_current else theme.BOARD
            if is_current:
                pill = pygame.Rect(round(left), round(row_top), round(width), round(row))
                pygame.draw.rect(surface, CURRENT_ROW, pill, border_radius=round(row / 2))
            ui.text(surface, str(number + 1), 13, theme.WHITE if is_current else ROW_NUMBER, (round(number_right), round(center_y)), "midright", bold=True)
            colors = rows[number] if number < len(rows) else []
            for index in range(CODE_LENGTH):
                center = (column_x(index), center_y)
                self.draw_hole(surface, center, peg, HOLE_CURRENT if is_current else HOLE)
                if is_current and index == len(state.guess):
                    self.draw_next(surface, center, peg, background)
                if index < len(colors):
                    born = self.peg_born.get((state.round, number, index, repr(colors[index])))
                    t = progress(self.age(born), POP_SECONDS)
                    scale = 0.4 + 0.6 * overshoot(t)
                    pygame.draw.aacircle(surface, mix(background, BLACK, 0.5 * t), (center[0], center[1] + 1), peg / 2 * scale)
                    draw_peg(surface, colors[index], center, size, alpha=min(1.0, t * 2), scale=(scale, scale))
            turn = state.history[number] if number < len(state.history) else None
            kinds = marker_kinds(turn.answer) if turn else ["none"] * CODE_LENGTH
            self.draw_markers(surface, (column_x(4), center_y), peg, kinds, background, self.marks_born.get((state.round, number)))

    def draw_cover(self, surface: pygame.Surface, center, size: int) -> None:
        """A covered place of the hidden code, with a question mark."""
        cover = pygame.Rect(0, 0, size, size)
        cover.center = (round(center[0]), round(center[1]))
        radius = round(size * 0.28)
        pygame.draw.rect(surface, COVER_SHADE, cover, border_radius=radius)
        pygame.draw.rect(surface, theme.BOARD_LINE, cover.inflate(0, -2).move(0, -1), border_radius=radius)
        ui.text(surface, "?", round(size * 0.55), COVER_MARK, cover.center, "center", bold=True)

    def draw_hole(self, surface: pygame.Surface, center, peg: float, color) -> None:
        """An empty hole, darker along its top edge."""
        radius = peg / 2
        pygame.draw.aacircle(surface, mix(color, BLACK, 0.35), center, radius)
        pygame.draw.aacircle(surface, color, (center[0], center[1] + 1), radius - 1)

    def draw_next(self, surface: pygame.Surface, center, peg: float, background) -> None:
        """The ring around the hole where the next peg goes. It pulses."""
        phase = self.clock / PULSE_SECONDS % 2
        t = phase if phase <= 1 else 2 - phase
        alpha = 0.6 - 0.4 * (1 - math.cos(math.pi * t)) / 2
        pygame.draw.aacircle(surface, mix(background, theme.WHITE, alpha), center, peg / 2 + 2, 2)

    def draw_markers(self, surface: pygame.Surface, center, peg: float, kinds: list[str], background, born: float | None) -> None:
        size = peg * 0.32
        spread = peg * 0.23
        for index, kind in enumerate(kinds):
            spot = (center[0] + (spread if index % 2 else -spread), center[1] + (spread if index >= 2 else -spread))
            if kind == "none":
                pygame.draw.aacircle(surface, mix(background, theme.WHITE, 0.16), spot, size / 2 * 0.45)
                continue
            t = progress(self.age(born) - index * MARK_DELAY, MARK_SECONDS)
            scale = 0.2 + 0.8 * ease_out_cubic(t)
            color = mix(background, WHITE, t)
            if kind == "right":
                pygame.draw.aacircle(surface, color, spot, size / 2 * scale)
            else:
                pygame.draw.aacircle(surface, color, spot, size / 2 * scale, max(1, round((peg * 0.06 + 0.75) * scale)))

    def draw_readout(self, surface: pygame.Surface, x: int, y: int) -> None:
        for piece in self.readout():
            if isinstance(piece, Marker):
                middle = (x + 6, y + ui.text_size("G", 16)[1] / 2 + 1)
                if piece.kind == "right":
                    pygame.draw.aacircle(surface, theme.TEXT, middle, 6)
                else:
                    pygame.draw.aacircle(surface, theme.TEXT, middle, 6, 2)
                x += 12
            else:
                x = ui.text(surface, piece, 16, theme.MUTED, (x, y)).right

    def draw_palette(self, surface: pygame.Surface, column: pygame.Rect, y: int) -> None:
        """The colors to pick, the button to take a peg back, and Check."""
        playing = self.is_playing()
        unit = min(56.0, (column.width - 7 * 6) / 8.75)
        check_width = min(104.0, unit * 1.75)
        total = 7 * unit + check_width + 7 * 6
        x = column.centerx - total / 2
        for color, button in enumerate(self.pick_buttons):
            button.rect = pygame.Rect(round(x + color * (unit + 6)), y, round(unit), PALETTE_HEIGHT)
            button.enabled = playing
            button.draw(surface)
            fade = 1.0 if playing else 0.45
            peg = round(min(26, unit * 0.85))
            # The peg, and the key's number under it, in the middle of the button.
            top = y + (PALETTE_HEIGHT - peg - 3 - 11) / 2
            draw_peg(surface, color, (button.rect.centerx, top + peg / 2), peg, alpha=fade)
            ui.text(surface, str(color + 1), 11, theme.MUTED if playing else theme.CONTROL_EDGE, (button.rect.centerx, top + peg + 3 + 11 / 2), "center")
        back = self.back_button
        back.rect = pygame.Rect(round(x + 6 * (unit + 6)), y, round(unit), PALETTE_HEIGHT)
        back.enabled = playing and len(self.state.guess) > 0
        back.draw(surface)
        icon = back_image(theme.TEXT if back.enabled else theme.CONTROL_EDGE, 22)
        surface.blit(icon, icon.get_rect(center=back.rect.center))
        self.check_button.rect = pygame.Rect(round(x + 7 * (unit + 6)), y, round(check_width), PALETTE_HEIGHT)
        self.check_button.enabled = playing and bool(self.rules.is_complete(self.state.guess))
        self.check_button.draw(surface)

    def draw_result(self, surface: pygame.Surface) -> None:
        state = self.state
        if state.status == "won":
            badge = "New best" if state.is_record else None
            ui.result_panel(surface, self.board_rect, "Code cracked!", ["You found it in"], guesses(len(state.history)), badge, self.result_button)
            return
        title = "Out of guesses" if state.status == "lost" else "You gave up"

        def draw_code(surface: pygame.Surface, rect: pygame.Rect) -> None:
            for index in range(CODE_LENGTH):
                color = state.code[index] if index < len(state.code) else None
                draw_peg(surface, color, (rect.centerx + (index - 1.5) * 42, rect.y + rect.height / 2), 36)

        # The pegs go where a score would, as tall as one.
        code = ui.Picture(3 * 42 + 36, ui.text_size(" ", 34, bold=True)[1], draw_code)
        ui.result_panel(surface, self.board_rect, title, ["The code was"], None, None, self.result_button, picture=code)

    def describe_pick(self, color: int) -> str:
        return f"{color_name(color)} (key {color + 1})"
