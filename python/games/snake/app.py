"""Snake on the screen: the board, the numbers, the buttons, and the snake
gliding from cell to cell."""

from __future__ import annotations

import random
from types import ModuleType

import pygame

from games.shared import storage, theme, ui
from games.shared.app import GameApp
from games.snake import sprites
from games.snake import state as play
from games.snake.model import COLS, ROWS, Cell, Direction

BEST_KEY = "snake.best"

#: By the key's place on the keyboard, so W A S D work on any layout.
ARROWS: dict[int, Direction] = {pygame.K_UP: "up", pygame.K_DOWN: "down", pygame.K_LEFT: "left", pygame.K_RIGHT: "right"}
LETTER_PLACES: dict[int, Direction] = {pygame.KSCAN_W: "up", pygame.KSCAN_S: "down", pygame.KSCAN_A: "left", pygame.KSCAN_D: "right"}
LETTERS: dict[int, Direction] = {pygame.K_w: "up", pygame.K_s: "down", pygame.K_a: "left", pygame.K_d: "right"}

ENDINGS = {
    "wall": "The snake hit the wall.",
    "self": "The snake ran into itself.",
    "full": "The snake fills the whole board.",
}

#: The head is drawn facing right, and turned clockwise to face the other ways.
HEAD_ROTATION = {"right": 0, "down": 90, "left": 180, "up": 270}

#: More parts than this can't fit on the board, so they aren't drawn.
MAX_PARTS = COLS * ROWS

#: How far the mouse has to move on the board, button down, to steer.
SWIPE_DISTANCE = 24

#: How long new food takes to pop up.
POP_SECONDS = 0.24


def part_size(index: int, length: int) -> float:
    """The last two parts get smaller toward the tip of the tail."""
    from_tail = length - 1 - index
    return 1.0 if from_tail >= 2 else 0.84 + from_tail * 0.08


def swipe_direction(dx: float, dy: float) -> Direction | None:
    if max(abs(dx), abs(dy)) < SWIPE_DISTANCE:
        return None
    if abs(dx) > abs(dy):
        return "right" if dx > 0 else "left"
    return "down" if dy > 0 else "up"


def pop_scale(progress: float) -> float:
    """The web version's cubic-bezier(0.3, 0, 0.3, 1.5): grows a little too
    big, then settles."""
    if progress >= 1:
        return 1.0
    low, high = 0.0, 1.0
    for _ in range(20):
        t = (low + high) / 2
        x = 3 * (1 - t) ** 2 * t * 0.3 + 3 * (1 - t) * t * t * 0.3 + t ** 3
        low, high = (t, high) if x < progress else (low, t)
    t = (low + high) / 2
    return 3 * (1 - t) * t * t * 1.5 + t ** 3


def load_best() -> int:
    best = storage.load(BEST_KEY, 0)
    return best if isinstance(best, int) and not isinstance(best, bool) and best > 0 else 0


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state = play.start_game(rules, load_best())
        self.saved_best = self.state.best
        #: Where each part was before the last move, so it can glide on from there.
        self.glide_from = self.state.snake
        self.glide = 0.0
        self.food_age = 0.0
        self.over_for = 0.0
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        #: Where the mouse went down on the board, and whether it has steered since.
        self.swipe: tuple[int, int, bool] | None = None
        # Its label changes; min_width keeps its width.
        self.pause_button = ui.Button("Start", self.toggle_pause, min_width=104)
        self.new_button = ui.Button("New game", self.new_game)
        self.result_button = ui.Button("New game", self.new_game, primary=True)
        self.resume_button = ui.Button("Resume", self.toggle_pause, primary=True)

    # Actions

    def new_game(self) -> None:
        self.state = play.new_game(self.rules, self.state)
        self.glide_from = self.state.snake
        self.food_age = 0.0
        self.over_for = 0.0

    def steer(self, direction: Direction) -> None:
        self.state = play.steer(self.rules, self.state, direction)

    def toggle_pause(self) -> None:
        self.state = play.toggle_pause(self.state)

    def tap(self) -> None:
        """A click on the board starts the game, or goes on after a pause."""
        if self.state.status in ("ready", "paused"):
            self.toggle_pause()

    def showing_result(self) -> bool:
        return self.state.status == "over" and self.over_for > 0.5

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
        elif event.type in (pygame.WINDOWFOCUSLOST, pygame.WINDOWMINIMIZED):
            # Leaving the window pauses the game, so the snake doesn't crash unseen.
            self.state = play.pause(self.state)
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1 and self.board_rect.collidepoint(event.pos):
            self.swipe = (*event.pos, False)
        elif event.type == pygame.MOUSEMOTION and self.swipe and event.buttons[0]:
            x, y, _ = self.swipe
            direction = swipe_direction(event.pos[0] - x, event.pos[1] - y)
            if direction:
                self.steer(direction)
                # Measure the next swipe from here, so one long drag can turn twice.
                self.swipe = (*event.pos, True)
        elif event.type == pygame.MOUSEBUTTONUP and event.button == 1:
            if self.swipe and not self.swipe[2]:
                self.tap()
            self.swipe = None

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.mod & (pygame.KMOD_CTRL | pygame.KMOD_ALT | pygame.KMOD_META):
            return
        scancode = getattr(event, "scancode", None)
        if scancode is not None and scancode != 0:
            direction = ARROWS.get(event.key) or LETTER_PLACES.get(scancode)
            is_p = scancode == pygame.KSCAN_P
        else:
            direction = ARROWS.get(event.key) or LETTERS.get(event.key)
            is_p = event.key == pygame.K_p
        over = self.state.status == "over"
        if direction and not over:
            self.steer(direction)
        elif (is_p or event.key == pygame.K_SPACE) and not over:
            self.toggle_pause()
        elif event.key in (pygame.K_RETURN, pygame.K_KP_ENTER) and over:
            self.new_game()

    # Time

    def update(self, seconds: float) -> None:
        before = self.state
        self.state = play.advance(self.rules, self.state, seconds, random.random)
        if self.state.snake is not before.snake:
            self.glide_from = before.snake
            self.glide = 0.0
        else:
            self.glide += seconds
        if self.state.food != before.food:
            self.food_age = 0.0
        else:
            self.food_age += seconds
        self.over_for = self.over_for + seconds if self.state.status == "over" else 0.0
        if self.state.best != self.saved_best:
            storage.save(BEST_KEY, self.state.best)
            self.saved_best = self.state.best

    # Drawing

    def readout(self) -> str:
        status = self.state.status
        if status == "ready":
            return "Press an arrow key or W A S D to start. Space or P pauses."
        if status == "playing":
            return "Eat the apples to grow. Keep clear of the walls and your tail."
        if status == "paused":
            return "Paused. Press Space or P to go on."
        return ENDINGS.get(self.state.ending or "", "")

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        # The board gets whatever room the header and the controls leave.
        board_height = max(150, rect.height - 66 - 24 - 104)
        width = min(rect.width - 20, board_height * COLS / ROWS, 960)
        cell = int(width // COLS)
        board = pygame.Rect(0, 0, cell * COLS, cell * ROWS)
        column = pygame.Rect(rect.centerx - board.width // 2 - 10, rect.y, board.width + 20, rect.height)
        top = ui.header(surface, column, "Snake", [("Score", str(self.state.score)), ("Best", str(self.state.best))])
        board.topleft = (column.x + 10, top + 24)
        self.board_rect = board
        ui.board_frame(surface, board)

        clip = surface.get_clip()
        surface.set_clip(board.clip(clip))
        try:
            self.draw_squares(surface, board, cell)
            self.draw_food(surface, board, cell)
            self.draw_snake(surface, board, cell)
        finally:
            # Also when the learner's code fails, so the crash screen and the guide still show.
            surface.set_clip(clip)

        ui.text(surface, self.readout(), 16, theme.MUTED, (board.x, board.bottom + 18))
        status = self.state.status
        self.pause_button.label = {"ready": "Start", "paused": "Resume"}.get(status, "Pause")
        self.pause_button.enabled = status != "over"
        ui.layout_row([self.pause_button, self.new_button], board.right, board.bottom + 52, align="right")
        self.pause_button.draw(surface)
        self.new_button.draw(surface)

        if self.showing_result():
            title = "You win!" if self.state.ending == "full" else "Game over"
            badge = "New best" if self.state.is_record else None
            ui.result_panel(surface, board, title, [self.readout()], str(self.state.score), badge, self.result_button)
        elif status == "paused":
            ui.result_panel(surface, board, "Paused", ["Press Space or P to go on."], None, None, self.resume_button)

    def draw_squares(self, surface: pygame.Surface, board: pygame.Rect, cell: int) -> None:
        """A faint checkerboard, each square one cell."""
        light = tuple(round(value + (255 - value) * 0.035) for value in theme.BOARD)
        for row in range(ROWS):
            for col in range(COLS):
                if (col + row) % 2:
                    surface.fill(light, (board.x + col * cell, board.y + row * cell, cell, cell))

    def draw_food(self, surface: pygame.Surface, board: pygame.Rect, cell: int) -> None:
        food = self.state.food
        if food is None:
            return
        size = cell - 2
        picture = sprites.apple(size)
        scale = pop_scale(self.food_age / POP_SECONDS)
        if scale != 1.0:
            side = max(1, round(size * scale))
            picture = pygame.transform.smoothscale(picture, (side, side))
        center = (board.x + (food.col + 0.5) * cell, board.y + (food.row + 0.5) * cell)
        surface.blit(picture, picture.get_rect(center=(round(center[0]), round(center[1]))))

    def draw_snake(self, surface: pygame.Surface, board: pygame.Rect, cell: int) -> None:
        parts = self.state.snake[:MAX_PARTS]
        interval = play.move_seconds(self.rules, self.state)
        progress = min(1.0, self.glide / interval) if interval > 0 else 1.0
        size = cell - 3
        # From the tail to the head, so the head is on top.
        for index in range(len(parts) - 1, -1, -1):
            col, row = parts[index]
            if index < len(self.glide_from):
                from_col, from_row = self.glide_from[index]
                col = from_col + (col - from_col) * progress
                row = from_row + (row - from_row) * progress
            if index == 0:
                angle = HEAD_ROTATION.get(play.facing(self.state), 0)
                picture = sprites.head(size, angle, self.state.status == "over")
            else:
                picture = sprites.body(size, index % 2 == 1, part_size(index, len(parts)))
            center = (board.x + (col + 0.5) * cell, board.y + (row + 0.5) * cell)
            surface.blit(picture, picture.get_rect(center=(round(center[0]), round(center[1]))))
