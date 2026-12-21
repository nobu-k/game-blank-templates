"""Tic-Tac-Toe on the screen: the board, the tally, the choices and the computer.
Every rule comes from self.rules, so this runs on a learner's functions too."""

from __future__ import annotations

from types import ModuleType

import pygame

from games.shared import theme, ui
from games.shared.theme import approach, ease_out, mix
from games.shared.app import GameApp
from games.tictactoe import saved
from games.tictactoe import state as play
from games.tictactoe.describe import line_name, square_name
from games.tictactoe.model import LEVELS
from games.tictactoe.shapes import mark_image

#: How long the computer seems to think, in seconds.
COMPUTER_DELAY = 0.45
#: How long the line shows before the result covers the middle.
RESULT_DELAY = 0.9
LEVEL_NAMES = {"easy": "Easy", "medium": "Medium", "hard": "Hard"}
ARROWS = {pygame.K_LEFT: (-1, 0), pygame.K_RIGHT: (1, 0), pygame.K_UP: (0, -1), pygame.K_DOWN: (0, 1)}
ENTER = (pygame.K_RETURN, pygame.K_KP_ENTER, pygame.K_SPACE)
SQUARE = theme.BOARD_LINE
SQUARE_HOVER = (47, 71, 91)
NUMBER = (127, 151, 170)
COLORS = {"X": (theme.RED, theme.RED_INK), "O": (theme.BLUE, theme.BLUE_INK)}
GAP = 8


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        players, level = saved.load_options()
        self.state = play.start_game(players, level, saved.load_tally())
        #: The square picked with the keyboard, or None while the mouse is used.
        self.cursor: int | None = None
        self.hovered: int | None = None
        #: The board the computer is thinking about, the square it picked, and for how long.
        self.plan_for: tuple | None = None
        self.plan: int | None = None
        self.thinking = 0.0
        #: The board on which the computer found no square to play, if any.
        self.stuck_on: tuple | None = None
        # Animations: how long ago each square got its mark or lit up, and the fades.
        self.seen: tuple = (None,) * 9
        self.mark_ages: dict[int, float] = {}
        self.lit_ages: dict[int, float] = {}
        self.hover_fade = [0.0] * 9
        self.ghost_fade = [0.0] * 9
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

    def place(self, square: int) -> None:
        before = self.state
        self.state = play.place(self.rules, self.state, square)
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
        return self.state.players == 1 and not self.is_over() and self.rules.next_mark(self.board) == "O"

    def next_mark(self):
        """The mark a click places now, or None while clicks do nothing."""
        if self.is_over() or self.is_computers_turn():
            return None
        return self.rules.next_mark(self.board)

    def result_shows(self) -> bool:
        return self.is_over() and self.over_for > RESULT_DELAY

    def name_of(self, mark: str) -> str:
        """"You" and "The computer" with 1 player, "X" and "O" with 2."""
        if self.state.players == 2:
            return mark
        return "You" if mark == "X" else "The computer"

    def title(self) -> str:
        won = self.winner()
        if won is None:
            return "It’s a draw"
        if self.state.players == 2:
            return f"{won} wins!"
        return "You win!" if won == "X" else "The computer wins"

    def how(self) -> str:
        lines = play.lit_lines(self.rules, self.board)
        if self.winner() is not None and lines:
            return f"Three {line_name(lines[0])}."
        return "Nobody got three in a row."

    def describe_turn(self) -> str:
        if self.is_over():
            title = self.title()
            return f"{title}{'' if title.endswith('!') else '.'} {self.how()}"
        if self.is_computers_turn():
            if self.stuck_on != tuple(self.board):
                return "The computer is thinking…"
            if len(self.rules.empty_squares(self.board)) == 0:
                return "The computer can’t find a free square."
            return "The computer can’t decide where to play."
        last = self.state.last_move
        mark = None if last is None else self.board[last]
        if last is None or mark is None:
            return "You play X. Pick a square." if self.state.players == 1 else "X begins."
        took = f"{self.name_of(mark)} took the {square_name(last)}."
        return took if self.state.players == 1 else f"{took} {self.rules.next_mark(self.board)}’s turn."

    def readout(self) -> str:
        focused = ""
        if self.cursor is not None and self.next_mark() is not None:
            name = square_name(self.cursor)
            focused = f"{name[0].upper()}{name[1:]}: {self.board[self.cursor] or 'free'}. "
        return focused + self.describe_turn()

    # Input

    def square_at(self, pos) -> int | None:
        for square, rect in enumerate(self.square_rects()):
            if rect.collidepoint(pos):
                return square
        return None

    def try_place(self, square: int) -> None:
        if self.next_mark() is not None:
            self.place(square)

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
            self.hovered = self.square_at(event.pos)
            if self.board_rect.inflate(20, 20).collidepoint(event.pos):
                self.cursor = None
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            square = self.square_at(event.pos)
            if square is not None:
                self.try_place(square)
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.key in ARROWS:
            if self.cursor is None:
                self.cursor = 4
            else:
                dx, dy = ARROWS[event.key]
                col = max(0, min(self.cursor % 3 + dx, 2))
                row = max(0, min(self.cursor // 3 + dy, 2))
                self.cursor = row * 3 + col
        elif event.key in ENTER:
            if self.result_shows():
                self.new_game()
            elif self.cursor is None:
                self.cursor = 4
            else:
                self.try_place(self.cursor)
        elif event.unicode and event.unicode in "123456789":
            self.cursor = int(event.unicode) - 1
            self.try_place(self.cursor)
        elif event.key == pygame.K_n:
            self.new_game()

    # Time

    def update(self, seconds: float) -> None:
        board = tuple(self.board)
        for square, mark in enumerate(board):
            if mark is None:
                self.mark_ages.pop(square, None)
            elif mark != self.seen[square]:
                self.mark_ages[square] = 0.0
        self.seen = board
        for square in self.mark_ages:
            self.mark_ages[square] += seconds

        lit = {square for line in play.lit_lines(self.rules, self.board) for square in line}
        self.lit_ages = {square: self.lit_ages.get(square, -seconds) + seconds for square in lit}
        self.won_for = self.won_for + seconds if self.winner() is not None else 0.0
        self.over_for = self.over_for + seconds if self.is_over() else 0.0

        playable = self.next_mark() is not None
        for square in range(9):
            empty = board[square] is None
            hover = playable and empty and square == self.hovered and self.cursor is None
            ghost = playable and empty and (square == self.cursor if self.cursor is not None else square == self.hovered)
            self.hover_fade[square] = approach(self.hover_fade[square], 1.0 if hover else 0.0, seconds / 0.16)
            self.ghost_fade[square] = approach(self.ghost_fade[square], 1.0 if ghost else 0.0, seconds / 0.12)
        self.numbers_fade = approach(self.numbers_fade, 1.0 if self.cursor is not None else 0.0, seconds / 0.12)

        self.think(board, seconds)

    def think(self, board: tuple, seconds: float) -> None:
        """The computer works out its square at once, so that an error in a step
        shows straight away, and plays it a moment later."""
        if not self.is_computers_turn():
            self.plan_for = None
            return
        if self.plan_for != board:
            self.plan_for = board
            self.plan = play.computer_move(self.rules, self.board, self.state.level)
            self.thinking = 0.0
        self.thinking += seconds
        if self.thinking < COMPUTER_DELAY or self.stuck_on == board:
            return
        square = self.plan
        if isinstance(square, int) and 0 <= square < 9:
            before = self.state
            self.place(square)
            if self.state is not before:
                return
        self.stuck_on = board

    # Drawing

    def square_rects(self) -> list[pygame.Rect]:
        size = (self.board_rect.width - 2 * GAP) / 3
        rects = []
        for square in range(9):
            x = self.board_rect.x + square % 3 * (size + GAP)
            y = self.board_rect.y + square // 3 * (size + GAP)
            rects.append(pygame.Rect(round(x), round(y), round(x + size) - round(x), round(y + size) - round(y)))
        return rects

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        players = self.state.players
        score = self.state.tally[play.opponent_of(players, self.state.level)]
        stats = [
            ("Wins" if players == 1 else "X wins", str(score.x)),
            ("Losses" if players == 1 else "O wins", str(score.o)),
            ("Draws", str(score.draws)),
        ]
        # The board gets whatever room the header, the readout and the controls leave.
        below = 10 + 52 + 40 + 12 + 40
        size = max(150, min(460, rect.width - 20, rect.bottom - (rect.y + 66 + 14 + 10) - below))
        column = pygame.Rect(0, rect.y, size + 20, rect.height)
        column.centerx = rect.centerx
        top = ui.header(surface, column, "Tic-Tac-Toe", stats) + 14
        self.board_rect = pygame.Rect(column.x + 10, top + 10, size, size)
        ui.board_frame(surface, self.board_rect)
        if self.cursor is not None:
            pygame.draw.rect(surface, theme.ACCENT, self.board_rect.inflate(32, 32), width=3, border_radius=19)
        self.draw_squares(surface)

        ui.text(surface, self.readout(), 16, theme.MUTED, (column.x, self.board_rect.bottom + 22))
        self.draw_controls(surface, column, self.board_rect.bottom + 52)

        if self.result_shows():
            ui.result_panel(surface, self.board_rect, self.title(), [self.how()], None, None, self.again_button)

    def draw_squares(self, surface: pygame.Surface) -> None:
        board = self.board
        lit = self.lit_ages
        next_mark = self.next_mark()
        has_winner = self.winner() is not None
        for square, rect in enumerate(self.square_rects()):
            mark = board[square]
            background = mix(SQUARE, SQUARE_HOVER, self.hover_fade[square])
            face = rect
            ink_color = None
            if square in lit and mark in COLORS:
                fill, ink_color = COLORS[mark]
                grow = ease_out(lit[square] / 0.28)
                background = mix(background, fill, grow)
                scale = 0.9 + 0.1 * grow
                face = pygame.Rect(0, 0, round(rect.width * scale), round(rect.height * scale))
                face.center = rect.center
            radius = round(face.width * 0.14)
            pygame.draw.rect(surface, background, face, border_radius=radius)
            if square == self.cursor:
                pygame.draw.rect(surface, theme.WHITE, rect.inflate(4, 4), width=3, border_radius=radius + 2)

            box = round(face.width * 0.74)
            if mark in COLORS:
                color = ink_color or COLORS[mark][0]
                if has_winner and square not in lit:
                    color = mix(background, color, 1 - 0.7 * min(1.0, self.won_for / 0.3))
                self.blit_mark(surface, mark, face.center, box, color, self.progress(mark, self.mark_ages.get(square, 1.0)))
            elif self.ghost_fade[square] > 0 and next_mark in COLORS:
                color = mix(background, COLORS[next_mark][0], 0.35 * self.ghost_fade[square])
                self.blit_mark(surface, next_mark, face.center, box, color, (1.0, 1.0))
            if mark is None and self.numbers_fade > 0:
                position = (rect.x + round(rect.width * 0.1), rect.y + round(rect.height * 0.07))
                ui.text(surface, str(square + 1), 15, mix(background, NUMBER, self.numbers_fade), position, bold=True)

    @staticmethod
    def progress(mark: str, age: float) -> tuple[float, float]:
        """How much of each stroke of a new mark is drawn: the cross one stroke
        after the other, the ring in one go."""
        if mark == "X":
            return (ease_out(age / 0.18), ease_out((age - 0.11) / 0.18))
        return (ease_out(age / 0.3), 1.0)

    @staticmethod
    def blit_mark(surface: pygame.Surface, mark: str, center, size: int, color, progress) -> None:
        image = mark_image(mark, size, color, progress)
        surface.blit(image, image.get_rect(center=center))

    def draw_controls(self, surface: pygame.Surface, column: pygame.Rect, y: int) -> None:
        ui.choice_row(surface, "Players", self.player_buttons, column.x, y, selected=self.state.players - 1)
        level = LEVELS.index(self.state.level)
        ui.choice_row(surface, "Level", self.level_buttons, column.right, y, selected=level, enabled=self.state.players == 1, align="right")

        ui.layout_row([self.new_button], column.right, y + 52, align="right")
        self.new_button.draw(surface)
