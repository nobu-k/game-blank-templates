"""Word Guess on the screen: the balloons, the word, the keys and the buttons.
Every rule comes from self.rules, so this runs on a learner's functions too."""

from __future__ import annotations

import functools
import math
from types import ModuleType

import pygame

from games.shared import theme, ui
from games.shared.app import GameApp
from games.shared.theme import ease_out, mix
from games.wordguess import saved
from games.wordguess import state as play
from games.wordguess.balloons import BALLOONS, draw_bunch
from games.wordguess.model import ALPHABET, BLANK, CHANCES, GameState, News

#: The game is drawn in a column this wide at most, as in the web version.
WIDTH = 672
#: The board inside its frame is this tall, or less in a small window.
BOARD_HEIGHT, SMALLEST_BOARD = 248, 180
#: Room under the board's frame for the readout, the keys and the buttons.
BELOW_BOARD = 253
#: The keys: rows of 9, 9 and 8, the last one centered, at most KEYS_WIDTH wide.
KEYS_WIDTH, KEY_HEIGHT, KEY_GAP = 544, 46, 6
#: Each tile is at most this wide, and 5/4 as tall.
TILE_WIDTH, TILE_GAP = 48, 8

# How long things take, in seconds.
RESULT_DELAY = 0.5
LETTER_SECONDS = 0.26
MISS_SECONDS = 0.22

ENTER_KEYS = (pygame.K_RETURN, pygame.K_KP_ENTER)
MODIFIERS = pygame.KMOD_CTRL | pygame.KMOD_ALT | pygame.KMOD_META

# The board's own colors: translucent white and black over the dark board, as in the web version.
BLACK = (0, 0, 0)
LABEL = mix(theme.BOARD, theme.WHITE, 0.65)
NONE_YET = mix(theme.BOARD, theme.WHITE, 0.4)
TILE = mix(theme.BOARD, theme.WHITE, 0.12)
TILE_LINE = mix(TILE, theme.WHITE, 0.55)
BLANK_TILE = mix(theme.BOARD, BLACK, 0.25)
BLANK_LINE = mix(BLANK_TILE, theme.WHITE, 0.3)
REVEALED_EDGE = mix(theme.BOARD, theme.WHITE, 0.35)
MISS = mix(theme.BOARD, theme.WHITE, 0.1)
#: The letter on a key that is in the word, dark on green.
RIGHT_INK = (8, 36, 20)


def balloons(amount: int) -> str:
    return "1 balloon" if amount == 1 else f"{amount} balloons"


def balloon_count(value) -> int:
    """A number of balloons the screen can draw: a whole number from 0 to CHANCES."""
    if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
        return CHANCES
    return max(0, min(math.floor(value), CHANCES))


def readout(news: News, status: str, word: str, left: int) -> str:
    """The line under the board: what just happened, or what to do next."""
    if status == "won":
        return f"You found {word} with {balloons(left)} left!"
    if status == "lost":
        return f"Out of balloons. The word was {word}."
    if news.kind == "skipped":
        return "A new word, and your streak starts again."
    if news.kind == "right":
        return f"Yes, {news.letter} is in the word!"
    if news.kind == "wrong":
        return f"No {news.letter} in this word."
    if news.kind == "again":
        return f"You tried {news.letter} already."
    return "Guess the word, one letter at a time."


def key_name(event: pygame.event.Event) -> str:
    """The character a key types, such as 'a', 'A' or '7', or for a key that
    types none, its name as pygame.key.name() gives it, such as 'return'."""
    typed = getattr(event, "unicode", "")
    if len(typed) == 1 and typed.isprintable():
        return typed
    return pygame.key.name(event.key)


def cubic_bezier(x1: float, y1: float, x2: float, y2: float):
    """An easing like CSS's cubic-bezier(x1, y1, x2, y2)."""

    def ease(t: float) -> float:
        t = max(0.0, min(t, 1.0))
        low, high = 0.0, 1.0
        for _ in range(24):
            u = (low + high) / 2
            x = 3 * (1 - u) ** 2 * u * x1 + 3 * (1 - u) * u * u * x2 + u**3
            low, high = (u, high) if x < t else (low, u)
        u = (low + high) / 2
        return 3 * (1 - u) ** 2 * u * y1 + 3 * (1 - u) * u * u * y2 + u**3

    return ease


#: Letters pop into their tiles, a little too big at first.
letter_pop = cubic_bezier(0.3, 0, 0.3, 1.4)


def growing_text(surface: pygame.Surface, string: str, size: int, color, center, grow: float, alpha: float) -> None:
    """Bold text around center, grown from nothing to full size and faded in."""
    if grow <= 0.01 or alpha <= 0:
        return
    image = ui.font(size, True).render(string, True, color)
    if abs(grow - 1) > 0.01:
        image = pygame.transform.smoothscale(image, (max(1, round(image.get_width() * grow)), max(1, round(image.get_height() * grow))))
    if alpha < 1:
        image.set_alpha(round(255 * alpha))
    surface.blit(image, image.get_rect(center=(round(center[0]), round(center[1]))))


def strike(surface: pygame.Surface, color, center, width: int, thickness: int = 2) -> None:
    """A line through text centered on center: how crossed out letters look."""
    left = round(center[0] - width / 2)
    pygame.draw.rect(surface, color, pygame.Rect(left, round(center[1]), width, thickness))


def dashed_rect(surface: pygame.Surface, color, rect: pygame.Rect, radius: int, width: int = 1, dash: float = 4, gap: float = 3) -> None:
    """The outline of a rounded rectangle, in dashes."""
    points = []
    corners = [
        (rect.right - radius, rect.top + radius, -90),
        (rect.right - radius, rect.bottom - radius, 0),
        (rect.left + radius, rect.bottom - radius, 90),
        (rect.left + radius, rect.top + radius, 180),
    ]
    for cx, cy, start in corners:
        for step in range(7):
            angle = math.radians(start + step * 15)
            points.append((cx + radius * math.cos(angle) - 0.5, cy + radius * math.sin(angle) - 0.5))
    points.append(points[0])
    travelled = 0.0
    for start, end in zip(points, points[1:]):
        length = math.dist(start, end)
        along = 0.0
        while along < length:
            phase = (travelled + along) % (dash + gap)
            piece = min(length - along, (dash - phase) if phase < dash else (dash + gap - phase))
            if phase < dash:
                a = along / length
                b = (along + piece) / length
                pygame.draw.line(
                    surface,
                    color,
                    (start[0] + (end[0] - start[0]) * a, start[1] + (end[1] - start[1]) * a),
                    (start[0] + (end[0] - start[0]) * b, start[1] + (end[1] - start[1]) * b),
                    width,
                )
            along += max(piece, 0.01)
        travelled += length


def underlined_tile(surface: pygame.Surface, rect: pygame.Rect, fill, line) -> None:
    """A tile with a lighter line along its bottom edge, like the web's inset shadow."""
    pygame.draw.rect(surface, line, rect, border_radius=8)
    pygame.draw.rect(surface, fill, pygame.Rect(rect.x, rect.y, rect.width, rect.height - 3), border_radius=8)


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state: GameState = play.start_game(play.new_entry(rules), saved.load_streak())
        #: Seconds since the game opened, and when each letter, miss and pop appeared.
        self.clock = 0.0
        self.letter_born: dict[tuple, float] = {}
        self.miss_born: dict[tuple, float] = {}
        self.popped_at: dict[tuple[int, int], float] = {}
        self.over_for = 0.0
        #: Keys held down, so that holding one guesses only once.
        self.held: set[int] = set()
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.key_buttons = [ui.Button(letter, functools.partial(self.guess, letter)) for letter in ALPHABET]
        self.new_button = ui.Button("New word", self.new_game)
        self.result_button = ui.Button("Next word", self.new_game, primary=True)

    # Actions

    def change(self, state: GameState) -> None:
        if state.streak != self.state.streak:
            saved.save_streak(state.streak)
        self.state = state

    def guess(self, letter: str) -> None:
        self.change(play.guess(self.rules, self.state, letter))

    def press(self, key: str) -> None:
        self.change(play.press_key(self.rules, self.state, key))

    def new_game(self) -> None:
        self.change(play.new_game(self.rules, self.state))

    # What the screen shows

    def is_playing(self) -> bool:
        return self.state.status == "playing"

    def result_shows(self) -> bool:
        return not self.is_playing() and self.over_for > RESULT_DELAY

    def left(self) -> int:
        """Balloons left, from 0 to CHANCES."""
        state = self.state
        return balloon_count(self.rules.misses_left(state.entry.word, state.guessed, CHANCES))

    def tiles(self) -> list[tuple[str, str]]:
        """What each tile shows, and how: 'found', 'blank' or 'revealed' (a letter
        that wasn't found, shown once the game is lost)."""
        word = self.state.entry.word
        tiles = []
        for index, letter in enumerate(self.rules.masked_word(word, self.state.guessed)):
            if letter != BLANK:
                tiles.append((letter, "found"))
            elif self.state.status == "lost":
                tiles.append((word[index] if index < len(word) else "", "revealed"))
            else:
                tiles.append(("", "blank"))
        return tiles

    def misses(self) -> list[str]:
        word = self.state.entry.word
        return [letter for letter in self.state.guessed if self.rules.is_miss(word, letter)]

    def readout_text(self) -> str:
        state = self.state
        return readout(state.news, state.status, state.entry.word, self.left())

    # Input

    def buttons(self) -> list[ui.Button]:
        buttons = [*self.key_buttons, self.new_button]
        return [*buttons, self.result_button] if self.result_shows() else buttons

    def handle_event(self, event: pygame.event.Event) -> None:
        if any(button.handle(event) for button in self.buttons()):
            return
        if event.type == pygame.KEYDOWN:
            if event.key in self.held:
                return
            self.held.add(event.key)
            if event.mod & MODIFIERS:
                return
            if event.key in ENTER_KEYS and not self.is_playing():
                self.new_game()
            else:
                self.press(key_name(event))
        elif event.type == pygame.KEYUP:
            self.held.discard(event.key)
        elif event.type == pygame.WINDOWFOCUSLOST:
            self.held.clear()

    # Animation

    def update(self, seconds: float) -> None:
        self.clock += seconds
        state = self.state
        letters = {}
        for index, (letter, look) in enumerate(self.tiles()):
            if letter:
                key = (state.round, index, letter, look)
                letters[key] = self.letter_born.get(key, self.clock)
        self.letter_born = letters
        self.miss_born = {
            (state.round, index, letter): self.miss_born.get((state.round, index, letter), self.clock)
            for index, letter in enumerate(self.misses())
        }
        misses = CHANCES - self.left()
        self.popped_at = {
            (state.round, index): self.popped_at.get((state.round, index), self.clock)
            for index, balloon in enumerate(BALLOONS)
            if misses >= balloon.pops_at
        }
        self.over_for = 0.0 if self.is_playing() else self.over_for + seconds

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        state = self.state
        left = self.left()
        stats = [
            ui.Stat("Balloons", str(left), suffix=f"/{CHANCES}"),
            ui.Stat("Streak", str(state.streak.current)),
            ui.Stat("Best", str(state.streak.best)),
        ]
        column = pygame.Rect(0, 0, min(rect.width, WIDTH), rect.height)
        column.midtop = rect.midtop
        top = ui.header(surface, column, "Word Guess", stats) + 14

        height = max(SMALLEST_BOARD, min(BOARD_HEIGHT, rect.bottom - BELOW_BOARD - 10 - (top + 10)))
        self.board_rect = pygame.Rect(column.x + 10, top + 10, column.width - 20, height)
        ui.board_frame(surface, self.board_rect)
        frame = self.board_rect.inflate(20, 20)
        self.draw_board(surface, self.board_rect, left)

        ui.text(surface, self.readout_text(), 16, theme.MUTED, (frame.x, frame.bottom + 12))
        keys_top = frame.bottom + 49
        self.draw_keys(surface, column, keys_top)

        controls_y = keys_top + 3 * KEY_HEIGHT + 2 * KEY_GAP + 14
        ui.layout_row([self.new_button], column.right, controls_y, align="right")
        self.new_button.draw(surface)
        ui.text(surface, "You can type the letters, too.", 15, theme.MUTED, (column.x, controls_y + 20), "midleft")

        if self.result_shows():
            self.draw_result(surface)

    def draw_board(self, surface: pygame.Surface, board: pygame.Rect, left: int) -> None:
        """The balloons on the left; the clue, the word and the misses beside them."""
        content = board.inflate(-40, -16)
        picture_width = max(112, min(208, round(content.width * 0.34)))
        # The balloons may use the board's whole height.
        picture = pygame.Rect(content.x, board.y, picture_width, board.height)
        text = pygame.Rect(picture.right + 24, content.y, content.right - picture.right - 24, content.height)
        draw_bunch(
            surface,
            picture,
            CHANCES - left,
            self.state.status == "won",
            self.clock,
            {index: born for (round, index), born in self.popped_at.items() if round == self.state.round},
        )

        tiles = self.tiles()
        count = len(tiles)
        width = min(TILE_WIDTH, (text.width - TILE_GAP * (count - 1)) / count) if count else TILE_WIDTH
        height = width * 5 / 4
        size = round(min(32, text.width / max(count, 4) * 0.6))
        word_top = round(text.centery - height / 2)
        row_left = text.centerx - (count * width + (count - 1) * TILE_GAP) / 2
        for index, (letter, look) in enumerate(tiles):
            tile = pygame.Rect(round(row_left + index * (width + TILE_GAP)), word_top, round(width), round(height))
            if look == "found":
                underlined_tile(surface, tile, TILE, TILE_LINE)
            elif look == "blank":
                underlined_tile(surface, tile, BLANK_TILE, BLANK_LINE)
            else:
                dashed_rect(surface, REVEALED_EDGE, tile.inflate(-2, -2), 7, 2)
            if letter:
                born = self.letter_born.get((self.state.round, index, letter, look), -math.inf)
                t = min(1.0, (self.clock - born) / LETTER_SECONDS)
                grow = 0.3 + 0.7 * letter_pop(t)
                color = theme.YELLOW if look == "revealed" else theme.WHITE
                growing_text(surface, letter, size, color, (tile.centerx, tile.centery - 1), grow, min(1.0, letter_pop(t)))

        self.draw_clue(surface, text, word_top - 12)
        self.draw_misses(surface, text, round(word_top + height + 12))

    def draw_clue(self, surface: pygame.Surface, text: pygame.Rect, bottom: int) -> None:
        category = str(self.state.entry.category)
        label_width = ui.text_size("Clue:", 16, bold=True)[0]
        pill_width = ui.text_size(category, 16, bold=True)[0] + 24
        pill_height = 26
        x = text.centerx - (label_width + 6 + pill_width) / 2
        pill = pygame.Rect(round(x + label_width + 6), bottom - pill_height, pill_width, pill_height)
        ui.text(surface, "Clue:", 16, LABEL, (round(x), pill.centery), "midleft", bold=True)
        pygame.draw.rect(surface, theme.YELLOW, pill, border_radius=pill_height // 2)
        ui.text(surface, category, 16, theme.BOARD, pill.center, "center", bold=True)

    def draw_misses(self, surface: pygame.Surface, text: pygame.Rect, top: int) -> None:
        """'Not in the word:' and the wrong letters, crossed out, in lines as wide as text."""
        misses = self.misses()
        chip = 26
        items: list[tuple[int, str]] = [(ui.text_size("Not in the word:", 15)[0], "label")]
        items += [(ui.text_size("none yet", 15)[0], "none")] if not misses else [(chip, letter) for letter in misses]
        lines: list[list[tuple[int, str, int]]] = [[]]
        width = 0
        for index, (item_width, item) in enumerate(items):
            needed = item_width if not lines[-1] else width + 6 + item_width
            if lines[-1] and needed > text.width:
                lines.append([])
                needed = item_width
            lines[-1].append((item_width, item, index - 1))
            width = needed
        clip = surface.get_clip()
        surface.set_clip(self.board_rect)
        y = top
        for line in lines:
            total = sum(item_width for item_width, _, _ in line) + 6 * (len(line) - 1)
            x = text.centerx - total / 2
            middle = y + 14
            for item_width, item, index in line:
                if item == "label":
                    ui.text(surface, "Not in the word:", 15, LABEL, (round(x), middle), "midleft")
                elif item == "none":
                    ui.text(surface, "none yet", 15, NONE_YET, (round(x), middle), "midleft")
                else:
                    self.draw_miss(surface, pygame.Rect(round(x), middle - chip // 2, chip, chip), item, index)
                x += item_width + 6
            y += 28 + 6
        surface.set_clip(clip)

    def draw_miss(self, surface: pygame.Surface, rect: pygame.Rect, letter: str, index: int) -> None:
        born = self.miss_born.get((self.state.round, index, letter), -math.inf)
        t = ease_out((self.clock - born) / MISS_SECONDS)
        if t < 1:
            size = max(1, round(rect.width * (0.3 + 0.7 * t)))
            rect = pygame.Rect(0, 0, size, size).move(rect.centerx - size // 2, rect.centery - size // 2)
        pygame.draw.rect(surface, mix(theme.BOARD, MISS, t), rect, border_radius=6)
        growing_text(surface, str(letter), 15, theme.WHITE, rect.center, 0.3 + 0.7 * t, t)
        if t >= 1:
            strike(surface, theme.RED, (rect.centerx, rect.centery), ui.text_size(str(letter), 15, bold=True)[0] + 2)

    def draw_keys(self, surface: pygame.Surface, column: pygame.Rect, top: int) -> None:
        """A key for every letter. Typing the letters does the same."""
        width = min(column.width, KEYS_WIDTH)
        unit = (width - 17 * KEY_GAP) / 18
        left = column.centerx - width / 2
        state = self.state
        playing = self.is_playing()
        for index, (letter, button) in enumerate(zip(ALPHABET, self.key_buttons)):
            row = min(index // 9, 2)
            place = (index - row * 9) * 2 + (1 if row == 2 else 0)
            x = left + place * (unit + KEY_GAP)
            button.rect = pygame.Rect(round(x), top + row * (KEY_HEIGHT + KEY_GAP), round(2 * unit + KEY_GAP), KEY_HEIGHT)
            look = self.rules.letter_state(state.entry.word, state.guessed, letter)
            used = look in ("right", "wrong")
            button.enabled = playing and not used
            self.draw_key(surface, button, look if used else "unused")

    def draw_key(self, surface: pygame.Surface, button: ui.Button, look: str) -> None:
        rect = button.rect
        if look == "right":
            pygame.draw.rect(surface, theme.GREEN, rect, border_radius=10)
            ui.text(surface, button.label, 20, RIGHT_INK, rect.center, "center", bold=True)
        elif look == "wrong":
            dashed_rect(surface, theme.CONTROL_EDGE, rect, 10)
            ui.text(surface, button.label, 20, theme.MUTED, rect.center, "center", bold=True)
            strike(surface, theme.MUTED, (rect.centerx, rect.centery), ui.text_size(button.label, 20, bold=True)[0] + 4)
        elif not button.enabled:
            # Faded, like a disabled button: 45% over the page.
            background = mix(theme.PAGE, theme.CONTROL, 0.45)
            pygame.draw.rect(surface, background, rect, border_radius=10)
            pygame.draw.rect(surface, mix(theme.PAGE, theme.CONTROL_EDGE, 0.45), rect, width=1, border_radius=10)
            ui.text(surface, button.label, 20, mix(background, theme.TEXT, 0.45), rect.center, "center", bold=True)
        else:
            hovered = rect.collidepoint(pygame.mouse.get_pos())
            pygame.draw.rect(surface, theme.CONTROL, rect, border_radius=10)
            pygame.draw.rect(surface, theme.ACCENT if hovered else theme.CONTROL_EDGE, rect, width=1, border_radius=10)
            ui.text(surface, button.label, 20, theme.TEXT, rect.center, "center", bold=True)

    def draw_result(self, surface: pygame.Surface) -> None:
        state = self.state
        word = str(state.entry.word)
        word_font = 28
        spacing = round(word_font * 0.1)
        letters = [ui.font(word_font, True).render(letter, True, theme.TEXT) for letter in word]
        word_width = sum(image.get_width() for image in letters) + spacing * max(0, len(letters) - 1)
        word_height = ui.text_size(" ", word_font, bold=True)[1]

        def draw_word(surface: pygame.Surface, x: float, y: float) -> None:
            for image in letters:
                surface.blit(image, (round(x), round(y)))
                x += image.get_width() + spacing

        if state.status == "won":
            streak = f"Streak: {state.streak.current}"
            badge = "New best" if state.is_record else None
            badge_width = ui.text_size(badge, 13, bold=True)[0] + 18 if badge else 0
            line_width = ui.text_size(streak, 16)[0] + (10 + badge_width if badge else 0)
            line_height = 26

            def draw_won(surface: pygame.Surface, rect: pygame.Rect) -> None:
                draw_word(surface, rect.centerx - word_width / 2, rect.y)
                y = rect.y + word_height + 4 + line_height / 2
                x = rect.centerx - line_width / 2
                end = ui.text(surface, streak, 16, theme.MUTED, (round(x), round(y)), "midleft").right
                if badge:
                    pill = pygame.Rect(end + 10, round(y - 12), badge_width, 24)
                    pygame.draw.rect(surface, theme.YELLOW, pill, border_radius=12)
                    ui.text(surface, badge, 13, (74, 50, 0), pill.center, "center", bold=True)

            picture = ui.Picture(max(word_width, line_width), word_height + 4 + line_height, draw_won)
            ui.result_panel(surface, self.board_rect, "You got it!", [], None, None, self.result_button, picture=picture)
        else:
            picture = ui.Picture(word_width, word_height, lambda surface, rect: draw_word(surface, rect.x, rect.y))
            ui.result_panel(surface, self.board_rect, "Out of balloons", ["The word was"], None, None, self.result_button, picture=picture)
