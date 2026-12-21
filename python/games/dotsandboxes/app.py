"""Dots and Boxes on the screen: the board, the score, the choices and the
computer. Every rule comes from self.rules, so this runs on a learner's
functions too."""

from __future__ import annotations

from types import ModuleType

import pygame

from games.dotsandboxes import saved
from games.dotsandboxes import state as play
from games.dotsandboxes.describe import box_count, line_name, player_name
from games.dotsandboxes.drawing import owner_at
from games.dotsandboxes.geometry import boxes_for, ends_of, line_after_key, on_board
from games.dotsandboxes.model import LEVELS, SIZES, Box, GameState, Line, Point
from games.dotsandboxes.shapes import COLORS, DOT, badge_image, draw_symbol
from games.shared import theme, ui
from games.shared.theme import ease_in_out, ease_out, mix
from games.shared.app import GameApp

#: How long the computer seems to think, in seconds.
COMPUTER_DELAY = 0.5
#: How long the last line shows before the result covers the board.
RESULT_DELAY = 0.5
LEVEL_NAMES = {"easy": "Easy", "medium": "Medium"}
ARROWS = {pygame.K_LEFT: "left", pygame.K_RIGHT: "right", pygame.K_UP: "up", pygame.K_DOWN: "down"}
ENTER = (pygame.K_RETURN, pygame.K_KP_ENTER, pygame.K_SPACE)
#: Board units, as in the web version: one box is 100 wide, with some room
#: around the outer dots.
UNIT = 100
PAD = 34
#: Where the keyboard cursor starts: the top left line.
FIRST_LINE = Line("across", 0, 0)
#: The board is drawn this many times bigger, then scaled down, for smooth edges.
SMOOTH = 2
#: The faint dashes where a line can go.
SLOT = mix(theme.BOARD, (255, 255, 255), 0.16)
#: The keyboard cursor: white at 32%.
CURSOR_RING = (255, 255, 255, 82)


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        players, level, size = saved.load_options()
        self.match = play.start_match(players, level, size)
        #: The line the pointer or the keyboard is on, and which of them put it there.
        self.cursor: Line | None = None
        self.cursor_source: str | None = None
        #: The game the computer is thinking about, the line it picked, and for how long.
        self.plan_for: GameState | None = None
        self.plan: Line | None = None
        self.thinking = 0.0
        #: The game in which the computer found no line to draw, if any.
        self.stuck_on: GameState | None = None
        #: What the board shows for a game: the free lines and the boxes with three sides.
        self.shown_for: GameState | None = None
        self.slots: list[Line] = []
        self.open_boxes: set[Box] = set()
        # Animations: how long ago each line was drawn and each box taken.
        self.line_ages: list[float] = []
        self.box_ages: dict[Box, float] = {}
        self.seen_owners: dict[Box, str] = {}
        self.clock = 0.0
        self.over_for = 0.0
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.player_buttons = [ui.Choice(str(count), lambda count=count: self.choose_players(count)) for count in (1, 2)]
        self.level_buttons = [ui.Choice(LEVEL_NAMES[level], lambda level=level: self.choose_level(level)) for level in LEVELS]
        self.size_buttons = [ui.Choice(f"{size}×{size}", lambda size=size: self.choose_size(size)) for size in SIZES]
        self.new_button = ui.Button("New game", self.new_game)
        self.again_button = ui.Button("Play again", self.new_game, primary=True)

    # Actions

    def choose_players(self, players: int) -> None:
        self.match = play.choose_players(self.match, players)
        self.save_options()

    def choose_level(self, level: str) -> None:
        self.match = play.choose_level(self.match, level)
        self.save_options()

    def choose_size(self, size: int) -> None:
        self.match = play.choose_size(self.match, size)
        self.save_options()

    def save_options(self) -> None:
        saved.save_options(self.match.players, self.match.level, self.match.size)

    def new_game(self) -> None:
        self.match = play.new_match(self.match)

    def try_draw(self, line: Line) -> None:
        """Draws line for the player whose turn it is, if they may."""
        if self.next_player() is not None and not self.rules.is_drawn(self.game.lines, line):
            self.match = play.draw(self.rules, self.match, line)

    def set_cursor(self, line: Line | None, source: str | None) -> None:
        self.cursor, self.cursor_source = line, source if line is not None else None

    # What the board says

    @property
    def game(self) -> GameState:
        return self.match.game

    def is_over(self) -> bool:
        return bool(self.rules.is_over(self.game))

    def is_computers_turn(self) -> bool:
        return self.match.players == 1 and not self.is_over() and self.game.turn == "red"

    def next_player(self) -> str | None:
        """The player whose line a click draws now, or None while clicks do nothing."""
        if self.is_over() or self.is_computers_turn() or self.game.turn not in COLORS:
            return None
        return self.game.turn

    def result_shows(self) -> bool:
        return self.is_over() and self.over_for > RESULT_DELAY

    def active(self) -> Line | None:
        """The cursor's line, if it's on this board. It may come from another
        board size, or from a line the learner's nearest_line put off the board."""
        return self.cursor if self.cursor is not None and on_board(self.cursor, self.game.size) else None

    def preview(self) -> Line | None:
        """The line a click or Enter would draw now, shown faintly."""
        active = self.active()
        if active is None or self.next_player() is None or self.rules.is_drawn(self.game.lines, active):
            return None
        return active

    def name_of(self, player: str) -> str:
        """"You" and "The computer" with 1 player, "Blue" and "Red" with 2."""
        if self.match.players == 2:
            return player_name(player)
        return "You" if player == "blue" else "The computer"

    def title(self) -> str:
        won = play.winner_of(self.rules, self.game)
        if won is None:
            return "It’s a draw"
        if self.match.players == 2:
            return f"{player_name(won)} wins!"
        return "You win!" if won == "blue" else "The computer wins"

    def describe_turn(self) -> str:
        game = self.game
        one = self.match.players == 1
        if self.is_over():
            blue, red = play.score_of(self.rules, game.owners)
            title = self.title()
            return f"{title}{'' if title.endswith('!') else '.'} {blue} to {red}."
        turn = play.last_turn(self.match.moves)
        taken = sum(move.taken for move in turn)
        mover = turn[0].player if turn else None
        goes_again = mover == game.turn

        if self.is_computers_turn():
            if self.stuck_on is game:
                return "The computer can’t find a line to draw."
            if goes_again and taken > 0:
                return f"The computer took {box_count(taken)} and goes again…"
            return "The computer is thinking…"
        if mover is None:
            return "You begin: draw a line between two dots." if one else "Blue begins: draw a line between two dots."
        if goes_again:
            return f"You took {box_count(taken)}. Draw again." if one else f"{self.name_of(mover)} took {box_count(taken)} and goes again."
        before = f"{self.name_of(mover)} took {box_count(taken)}. " if taken > 0 else ""
        return f"{before}Your turn." if one else f"{before}{player_name(game.turn)}’s turn."

    def readout(self) -> str:
        focused = ""
        active = self.active()
        if active is not None and self.cursor_source == "keyboard":
            drawn = "drawn" if self.rules.is_drawn(self.game.lines, active) else "free"
            focused = f"{line_name(active)}: {drawn}. "
        return focused + self.describe_turn()

    # Input

    def line_at(self, pos) -> Line | None:
        """The line closest to a position on the screen, by the learner's nearest_line."""
        size = self.game.size
        span = size * UNIT + 2 * PAD

        def to_board(offset: float, length: int) -> float:
            # Kept on the board, and just short of its right and bottom edges.
            return min(max((offset / length * span - PAD) / UNIT, 0), size - 0.001)

        rect = self.board_rect
        point = Point(to_board(pos[0] - rect.x, rect.width), to_board(pos[1] - rect.y, rect.height))
        line = self.rules.nearest_line(point)
        return line if on_board(line, size) else None

    def line_center(self, line: Line) -> tuple[int, int]:
        """Where the middle of a line is on the screen, for tests."""
        start, end = ends_of(line)
        x, y = self.to_screen((start.x + end.x) / 2 * UNIT, (start.y + end.y) / 2 * UNIT)
        return round(x), round(y)

    def to_screen(self, x: float, y: float) -> tuple[float, float]:
        scale = self.board_rect.width / (self.game.size * UNIT + 2 * PAD)
        return self.board_rect.x + (x + PAD) * scale, self.board_rect.y + (y + PAD) * scale

    def handle_event(self, event: pygame.event.Event) -> None:
        buttons = [*self.player_buttons, *self.size_buttons, self.new_button]
        if self.match.players == 1:
            buttons += self.level_buttons
        if self.result_shows():
            buttons.append(self.again_button)
        if event.type == pygame.MOUSEBUTTONDOWN and not self.board_rect.collidepoint(event.pos) and self.cursor_source == "keyboard":
            self.set_cursor(None, None)
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.MOUSEMOTION:
            if self.board_rect.collidepoint(event.pos):
                line = self.line_at(event.pos)
                if line is None or self.cursor_source != "mouse" or self.cursor != line:
                    self.set_cursor(line, "mouse")
            elif self.cursor_source == "mouse":
                self.set_cursor(None, None)
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1 and self.board_rect.collidepoint(event.pos):
            if not self.result_shows():
                line = self.line_at(event.pos)
                if line is not None:
                    self.try_draw(line)
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def handle_key(self, event: pygame.event.Event) -> None:
        active = self.active()
        if event.key in ARROWS:
            self.set_cursor(line_after_key(active, ARROWS[event.key], self.game.size) if active else FIRST_LINE, "keyboard")
        elif event.key in ENTER:
            if self.result_shows():
                self.new_game()
            elif active is not None:
                self.try_draw(active)
                self.set_cursor(active, "keyboard")
            else:
                self.set_cursor(FIRST_LINE, "keyboard")
        elif event.key == pygame.K_n:
            self.new_game()

    # Time

    def update(self, seconds: float) -> None:
        game = self.game
        self.clock += seconds
        # Lines are only ever added, or all taken away for a new game.
        del self.line_ages[len(game.lines) :]
        self.line_ages += [0.0] * (len(game.lines) - len(self.line_ages))
        self.line_ages = [age + seconds for age in self.line_ages]

        owners = {}
        for box in boxes_for(game.size):
            owner = owner_at(game.owners, box.row, box.col)
            if owner is not None:
                owners[box] = owner
        self.box_ages = {box: (self.box_ages.get(box, 0.0) if self.seen_owners.get(box) == owner else 0.0) + seconds for box, owner in owners.items()}
        self.seen_owners = owners

        self.over_for = self.over_for + seconds if self.is_over() else 0.0
        self.think(seconds)

    def think(self, seconds: float) -> None:
        """The computer works out its line at once, so that an error in a step
        shows straight away, and draws it a moment later."""
        game = self.game
        if not self.is_computers_turn():
            self.plan_for = None
            return
        if self.plan_for is not game:
            self.plan_for = game
            self.plan = play.computer_line(self.rules, game, self.match.level)
            self.thinking = 0.0
        self.thinking += seconds
        if self.thinking < COMPUTER_DELAY or self.stuck_on is game:
            return
        line = self.plan
        if on_board(line, game.size) and not self.rules.is_drawn(game.lines, line):
            before = self.match
            self.match = play.draw(self.rules, self.match, line)
            if self.match is not before:
                return
        self.stuck_on = game

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        game = self.game
        blue, red = play.score_of(self.rules, game.owners)
        over = self.is_over()
        # The board gets whatever room the header, the readout and the controls leave.
        below = 76 + 40 + 12 + 40
        size = max(150, min(456, rect.width - 20, rect.bottom - (rect.y + 66 + 14 + 10) - below))
        column = pygame.Rect(0, rect.y, size + 20, rect.height)
        column.centerx = rect.centerx
        one = self.match.players == 1
        stats = [("blue", "You" if one else "Blue", blue), ("red", "Computer" if one else "Red", red)]
        top = draw_header(surface, column, "Dots and Boxes", stats, None if over else game.turn) + 14
        self.board_rect = pygame.Rect(column.x + 10, top + 10, size, size)
        ui.board_frame(surface, self.board_rect)
        if self.cursor_source == "keyboard":
            pygame.draw.rect(surface, theme.ACCENT, self.board_rect.inflate(32, 32), width=3, border_radius=19)
        self.draw_board(surface)

        ui.text(surface, self.readout(), 16, theme.MUTED, (column.x, self.board_rect.bottom + 22), wrap=column.width)
        self.draw_controls(surface, column, self.board_rect.bottom + 76)

        if self.result_shows():
            ui.result_panel(surface, self.board_rect, self.title(), [], f"{blue} to {red}", None, self.again_button)

    def what_shows(self) -> tuple[list[Line], set[Box]]:
        """The free lines and the boxes with three sides, worked out once per game."""
        game = self.game
        if self.shown_for is not game:
            self.shown_for = game
            self.slots = [line for line in self.rules.all_lines(game.size) if on_board(line, game.size) and not self.rules.is_drawn(game.lines, line)]
            self.open_boxes = {
                box
                for box in boxes_for(game.size)
                if owner_at(game.owners, box.row, box.col) is None and self.rules.sides_drawn(game.lines, box) == 3
            }
        return self.slots, self.open_boxes

    def draw_board(self, surface: pygame.Surface) -> None:
        game = self.game
        size = game.size
        scale = self.board_rect.width * SMOOTH / (size * UNIT + 2 * PAD)
        big = pygame.Surface((self.board_rect.width * SMOOTH, self.board_rect.height * SMOOTH))
        big.fill(theme.BOARD)

        def at(x: float, y: float) -> tuple[float, float]:
            return (x + PAD) * scale, (y + PAD) * scale

        def capsule(color, start, end, width: float, target: pygame.Surface = big, offset=(0, 0)) -> None:
            """A straight line across or down with round ends, from start to end in board units."""
            (x1, y1), (x2, y2) = at(*start), at(*end)
            thick = width * scale
            shape = pygame.Rect(round(min(x1, x2) - thick / 2 - offset[0]), round(min(y1, y2) - thick / 2 - offset[1]), round(abs(x2 - x1) + thick), round(abs(y2 - y1) + thick))
            pygame.draw.rect(target, color, shape, border_radius=min(shape.width, shape.height) // 2)

        slots, open_boxes = self.what_shows()
        next_player = self.next_player()
        preview = self.preview()
        preview_boxes = set()
        if preview is not None:
            found = self.rules.completed_by(game.lines, preview, size)
            preview_boxes = {box for box in found if isinstance(box, tuple)} if isinstance(found, list) else set()

        # Boxes: a player's color and symbol, or faintly lit with three sides.
        phase = (self.clock % 2.8) / 1.4
        glow = 0.07 + 0.09 * ease_in_out(phase if phase <= 1 else 2 - phase)
        for box in boxes_for(size):
            owner = owner_at(game.owners, box.row, box.col)
            x, y = at(box.col * UNIT + 13, box.row * UNIT + 13)
            face = pygame.Rect(round(x), round(y), round(74 * scale), round(74 * scale))
            if owner in COLORS:
                grow = ease_out(self.box_ages.get(box, 1.0) / 0.32)
                fill, ink = COLORS[owner]
                claimed = face.scale_by(0.6 + 0.4 * grow)
                pygame.draw.rect(big, mix(theme.BOARD, fill, grow), claimed, border_radius=round(9 * scale))
                draw_symbol(big, owner, mix(theme.BOARD, ink, grow), claimed.center, 48 * scale * (0.6 + 0.4 * grow))
                continue
            background = theme.BOARD
            if box in open_boxes:
                background = mix(theme.BOARD, (255, 255, 255), glow)
                pygame.draw.rect(big, background, face, border_radius=round(9 * scale))
            if next_player is not None and box in preview_boxes:
                draw_symbol(big, next_player, mix(background, COLORS[next_player][0], 0.6), face.center, 48 * scale)

        # Faint dashes where lines can go.
        for line in slots:
            start, end = ends_of(line)
            dx, dy = end.x - start.x, end.y - start.y
            for dash in range(0, UNIT, 12):
                a = (start.x * UNIT + dx * dash, start.y * UNIT + dy * dash)
                capsule(SLOT, a, (a[0] + dx * 3, a[1] + dy * 3), 3)

        # The keyboard cursor, also on a line that is drawn.
        active = self.active()
        if active is not None and self.cursor_source == "keyboard":
            start, end = ends_of(active)
            (x1, y1), (x2, y2) = at(start.x * UNIT, start.y * UNIT), at(end.x * UNIT, end.y * UNIT)
            thick = 26 * scale
            ring = pygame.Surface((round(abs(x2 - x1) + thick) + 2, round(abs(y2 - y1) + thick) + 2), pygame.SRCALPHA)
            corner = (min(x1, x2) - thick / 2, min(y1, y2) - thick / 2)
            capsule(CURSOR_RING, (start.x * UNIT, start.y * UNIT), (end.x * UNIT, end.y * UNIT), 26, ring, (round(corner[0]), round(corner[1])))
            big.blit(ring, (round(corner[0]), round(corner[1])))

        # The lines, in the color of who drew them; the newest one a bit thicker.
        drawn_by = {move.line: move.player for move in self.match.moves}
        last = self.match.moves[-1].line if self.match.moves else None
        for index, line in enumerate(game.lines):
            if not on_board(line, size):
                continue
            player = drawn_by.get(line)
            color = COLORS[player][0] if player in COLORS else DOT
            age = self.line_ages[index] if index < len(self.line_ages) else 1.0
            start, end = ends_of(line)
            grow = ease_out(age / 0.22)
            tip = (start.x + (end.x - start.x) * grow, start.y + (end.y - start.y) * grow)
            capsule(color, (start.x * UNIT, start.y * UNIT), (tip[0] * UNIT, tip[1] * UNIT), 13 if line == last else 10)

        if preview is not None and next_player is not None:
            start, end = ends_of(preview)
            capsule(mix(theme.BOARD, COLORS[next_player][0], 0.65), (start.x * UNIT, start.y * UNIT), (end.x * UNIT, end.y * UNIT), 10)

        for row in range(size + 1):
            for col in range(size + 1):
                pygame.draw.circle(big, DOT, at(col * UNIT, row * UNIT), 9 * scale)

        surface.blit(pygame.transform.smoothscale(big, self.board_rect.size), self.board_rect.topleft)

    def draw_controls(self, surface: pygame.Surface, column: pygame.Rect, y: int) -> None:
        match = self.match
        ui.choice_row(surface, "Players", self.player_buttons, column.x, y, selected=match.players - 1)
        level = LEVELS.index(match.level)
        ui.choice_row(surface, "Level", self.level_buttons, column.right, y, selected=level, enabled=match.players == 1, align="right")

        y += 52
        ui.choice_row(surface, "Boxes", self.size_buttons, column.x, y, selected=SIZES.index(match.size))
        ui.layout_row([self.new_button], column.right, y, align="right")
        self.new_button.draw(surface)


def draw_header(surface: pygame.Surface, rect: pygame.Rect, title: str, stats: list[tuple[str, str, int]], turn: str | None) -> int:
    """Like ui.header, with each player's badge by their name and a bar under
    the one whose turn it is. Returns the bottom. ui.Stat has icons and the
    bar too, but this header is spaced more tightly, as on the web page."""
    ui.text(surface, title, 30, theme.TEXT, (rect.x, rect.y + 58), "bottomleft", bold=True)
    x = rect.right
    for player, label, value in reversed(stats):
        width = max(48, ui.text_size(str(value), 24, bold=True)[0], 22 + ui.text_size(label, 14)[0])
        x -= width
        surface.blit(badge_image(player, 16), (x, rect.y + 15))
        ui.text(surface, label, 14, theme.MUTED, (x + 22, rect.y + 13))
        ui.text(surface, str(value), 24, theme.TEXT, (x, rect.y + 30), bold=True)
        if player == turn:
            pygame.draw.rect(surface, theme.ACCENT, (x, rect.y + 63, width, 3), border_radius=2)
        x -= 20
    return rect.y + 66
