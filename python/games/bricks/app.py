"""Bricks on the screen: the wall, the paddle and the ball, the numbers and the
buttons. Every rule comes from self.rules, so this runs on a learner's
functions too."""

from __future__ import annotations

import functools
import math
from types import ModuleType

import pygame

from games.bricks import state as play
from games.bricks.model import BALL_RADIUS, HEIGHT, PADDLE_HEIGHT, PADDLE_WIDTH, PADDLE_Y, WIDTH, Brick
from games.shared import storage, theme, ui
from games.shared.theme import mix
from games.shared.app import GameApp

BEST_KEY = "bricks.best"

#: The web version's --white, for the paddle, the ball and the banner.
CHALK = (242, 245, 247)

#: Each row has its own color and mark, so color is never the only cue.
MARKS = ["circle", "diamond", "square", "triangle", "plus"]

#: Shapes are drawn this many times bigger, then shrunk, for smooth edges.
SMOOTH = 4

#: How long a broken brick takes to swell and fade, and a new level's banner to appear.
BURST_SECONDS = 0.24
BANNER_SECONDS = 0.36

#: By the key's place on the keyboard, so A and D work on any layout.
ARROWS = {pygame.K_LEFT: "left", pygame.K_RIGHT: "right", pygame.K_UP: "launch"}
LETTER_PLACES = {pygame.KSCAN_A: "left", pygame.KSCAN_D: "right", pygame.KSCAN_W: "launch", pygame.KSCAN_P: "pause"}
LETTERS = {pygame.K_a: "left", pygame.K_d: "right", pygame.K_w: "launch", pygame.K_p: "pause"}


def key_role(event: pygame.event.Event) -> str | None:
    """What a key does in the game: left, right, launch, pause or enter."""
    if event.key in ARROWS:
        return ARROWS[event.key]
    if event.key == pygame.K_SPACE:
        return "pause"
    if event.key in (pygame.K_RETURN, pygame.K_KP_ENTER):
        return "enter"
    scancode = getattr(event, "scancode", None)
    if scancode:
        return LETTER_PLACES.get(scancode)
    return LETTERS.get(event.key)


def ease_out(progress: float) -> float:
    """CSS's ease-out, cubic-bezier(0, 0, 0.58, 1)."""
    if progress >= 1:
        return 1.0
    if progress <= 0:
        return 0.0
    low, high = 0.0, 1.0
    for _ in range(20):
        t = (low + high) / 2
        x = 3 * (1 - t) * t * t * 0.58 + t**3
        low, high = (t, high) if x < progress else (low, t)
    t = (low + high) / 2
    return 3 * (1 - t) * t * t + t**3


def load_best() -> int:
    best = storage.load(BEST_KEY, 0)
    return best if isinstance(best, int) and not isinstance(best, bool) and best > 0 else 0


def finite(value: float, limit: float = 100000.0) -> float:
    """value, kept to a size pygame can draw, for a ball a learner's code sent far away."""
    if not isinstance(value, (int, float)) or math.isnan(value):
        return limit
    return max(-limit, min(limit, value))


@functools.lru_cache(maxsize=64)
def brick_picture(row: int, width: int, height: int, scale: float) -> pygame.Surface:
    """A brick of row, width by height pixels: its face, a shine along the top and its mark."""
    fill, ink = theme.PIECES[row % len(theme.PIECES)]
    unit = scale * SMOOTH
    canvas = pygame.Surface((width * SMOOTH, height * SMOOTH), pygame.SRCALPHA)
    pygame.draw.rect(canvas, fill, canvas.get_rect(), border_radius=round(3.5 * unit))
    shine = pygame.Rect(round(3 * unit), round(2 * unit), max(0, width * SMOOTH - round(6 * unit)), round(2.5 * unit))
    pygame.draw.rect(canvas, mix(fill, (255, 255, 255), 0.28), shine, border_radius=round(1.25 * unit))
    size = min(height * 0.72, width * 0.5) * SMOOTH
    mark = pygame.Rect(0, 0, round(size), round(size))
    mark.center = canvas.get_rect().center
    ui.symbol(canvas, MARKS[row % len(MARKS)], ink, mark)
    return pygame.transform.smoothscale(canvas, (width, height))


@functools.lru_cache(maxsize=8)
def paddle_picture(width: int, height: int, scale: float) -> pygame.Surface:
    unit = scale * SMOOTH
    canvas = pygame.Surface((width * SMOOTH, height * SMOOTH), pygame.SRCALPHA)
    pygame.draw.rect(canvas, CHALK, canvas.get_rect(), border_radius=height * SMOOTH // 2)
    shine = pygame.Rect(round(6 * unit), round(2 * unit), max(0, width * SMOOTH - round(12 * unit)), round(2 * unit))
    pygame.draw.rect(canvas, (255, 255, 255), shine, border_radius=round(unit))
    return pygame.transform.smoothscale(canvas, (width, height))


@functools.lru_cache(maxsize=8)
def ball_picture(radius: float, glow: float) -> pygame.Surface:
    """The ball with a soft glow around it."""
    side = math.ceil((radius + glow) * 2) + 2
    canvas = pygame.Surface((side * SMOOTH, side * SMOOTH), pygame.SRCALPHA)
    center = (side * SMOOTH / 2, side * SMOOTH / 2)
    rings = 12
    for ring in range(rings):
        # From the outside in, each ring a little brighter.
        reach = (radius + glow * (1 - ring / rings)) * SMOOTH
        alpha = round(115 * ((ring + 1) / rings) ** 2)
        pygame.draw.circle(canvas, (255, 255, 255, alpha), center, reach)
    pygame.draw.circle(canvas, CHALK, center, radius * SMOOTH)
    return pygame.transform.smoothscale(canvas, (side, side))


@functools.lru_cache(maxsize=4)
def field_picture(width: int, height: int) -> pygame.Surface:
    """The field's background: light falls from the top, and the floor under
    the paddle is darker. Its corners are rounded."""
    field = pygame.Surface((width, height), pygame.SRCALPHA)
    radius = 6
    for y in range(height):
        at = (y + 0.5) / height
        if at < 0.45:
            color = mix(theme.BOARD, (255, 255, 255), 0.04 * (1 - at / 0.45))
        else:
            color = mix(theme.BOARD, (0, 0, 0), 0.18 * (at - 0.45) / 0.55)
        edge = min(y + 0.5, height - y - 0.5)
        inset = 0
        if edge < radius:
            inset = round(radius - math.sqrt(radius * radius - (radius - edge) ** 2))
        pygame.draw.line(field, color, (inset, y), (width - 1 - inset, y))
    return field


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state = play.start_game(rules, load_best())
        self.saved_best = self.state.best
        #: Whether the left and the right keys are held down.
        self.held = {"left": False, "right": False}
        #: The pause keys held down, so holding one doesn't pause again and again.
        self.pause_keys: set[int] = set()
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        #: Whether the mouse button went down on the board.
        self.pressed = False
        #: Bricks broken lately, each with the seconds since it broke.
        self.bursts: list[tuple[Brick, float]] = []
        self.seen_hits = 0
        self.banner_age = 0.0
        self.over_for = 0.0
        # Its label changes; min_width keeps its width.
        self.pause_button = ui.Button("Launch", self.toggle_pause, min_width=104)
        self.new_button = ui.Button("New game", self.new_game)
        self.result_button = ui.Button("New game", self.new_game, primary=True)
        self.resume_button = ui.Button("Resume", self.toggle_pause, primary=True)

    # Actions

    def new_game(self) -> None:
        self.state = play.new_game(self.rules, self.state)
        self.over_for = 0.0
        self.steer_with_keys()

    def toggle_pause(self) -> None:
        self.state = play.toggle_pause(self.rules, self.state)

    def launch(self) -> None:
        self.state = play.launch(self.rules, self.state)

    def aim(self, x: float) -> None:
        self.state = play.aim(self.rules, self.state, x)

    def steer_with_keys(self) -> None:
        left, right = self.held["left"], self.held["right"]
        self.state = play.steer(self.state, 0 if left == right else 1 if right else -1)

    def tap(self) -> None:
        """A click on the board launches the ball, or goes on after a pause."""
        if self.state.status in ("serve", "paused"):
            self.toggle_pause()

    def leave(self) -> None:
        """Leaving the window pauses the game, so the ball isn't lost unseen."""
        self.held = {"left": False, "right": False}
        self.pause_keys.clear()
        self.state = play.pause(self.state)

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
            self.key_down(event)
        elif event.type == pygame.KEYUP:
            self.key_up(event)
        elif event.type in (pygame.WINDOWFOCUSLOST, pygame.WINDOWMINIMIZED):
            self.leave()
        elif event.type == pygame.MOUSEMOTION:
            if self.board_rect.collidepoint(event.pos):
                self.aim(self.field_x(event.pos[0]))
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            self.pressed = self.board_rect.collidepoint(event.pos)
        elif event.type == pygame.MOUSEBUTTONUP and event.button == 1:
            if self.pressed and self.board_rect.collidepoint(event.pos):
                self.tap()
            self.pressed = False

    def field_x(self, x: int) -> float:
        """Where on the field, in units across, the window's x is."""
        return (x - self.board_rect.x) / max(1, self.board_rect.width) * WIDTH

    def key_down(self, event: pygame.event.Event) -> None:
        if event.mod & (pygame.KMOD_CTRL | pygame.KMOD_ALT | pygame.KMOD_META):
            return
        role = key_role(event)
        status = self.state.status
        if role in ("left", "right"):
            self.held[role] = True
            self.steer_with_keys()
        elif role == "launch" and status == "serve":
            self.launch()
        elif role == "pause" and status != "over":
            if event.key not in self.pause_keys:
                self.toggle_pause()
        elif role == "enter" and status == "over":
            self.new_game()
        if role == "pause":
            self.pause_keys.add(event.key)

    def key_up(self, event: pygame.event.Event) -> None:
        role = key_role(event)
        if role in ("left", "right"):
            self.held[role] = False
            self.steer_with_keys()
        elif role == "pause":
            self.pause_keys.discard(event.key)

    # Time

    def update(self, seconds: float) -> None:
        self.state = play.advance(self.rules, self.state, seconds)
        # Each broken brick swells and fades once.
        self.bursts = [(brick, age + seconds) for brick, age in self.bursts if age + seconds < BURST_SECONDS]
        hits = self.state.hits
        if hits < self.seen_hits:
            self.bursts = []
        elif hits > self.seen_hits:
            fresh = self.state.broken[max(0, len(self.state.broken) - (hits - self.seen_hits)) :]
            self.bursts += [(brick, 0.0) for brick in fresh]
        self.seen_hits = hits
        self.banner_age = self.banner_age + seconds if self.showing_banner() else 0.0
        self.over_for = self.over_for + seconds if self.state.status == "over" else 0.0
        if self.state.best != self.saved_best:
            storage.save(BEST_KEY, self.state.best)
            self.saved_best = self.state.best

    # Drawing

    def showing_banner(self) -> bool:
        return self.state.status == "serve" and self.state.serve == "cleared"

    def readout(self) -> str:
        state = self.state
        launch = "Click or press Space to launch."
        if state.status == "serve":
            if state.serve == "missed":
                lives = "1 life" if state.lives == 1 else f"{state.lives} lives"
                return f"Missed! {lives} left. {launch}"
            if state.serve == "cleared":
                return f"Level {state.level}: the ball is a little faster. {launch}"
            return f"Move the paddle with the mouse, the arrow keys or A D. {launch}"
        if state.status == "playing":
            return "Break every brick. Don’t let the ball past the paddle."
        if state.status == "paused":
            return "Paused. Press Space or P to go on."
        return f"The last ball got away on level {state.level}."

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        # The board gets whatever room the header and the controls leave.
        board_height = max(150, rect.height - 66 - 24 - 104)
        width = min(rect.width - 20, board_height * WIDTH / HEIGHT, 940)
        scale = width / WIDTH
        board = pygame.Rect(0, 0, round(WIDTH * scale), round(HEIGHT * scale))
        column = pygame.Rect(rect.centerx - board.width // 2 - 10, rect.y, board.width + 20, rect.height)
        state = self.state
        stats = [("Score", str(state.score)), ("Level", str(state.level)), ("Lives", str(state.lives)), ("Best", str(state.best))]
        top = ui.header(surface, column, "Bricks", stats)
        board.topleft = (column.x + 10, top + 24)
        self.board_rect = board
        ui.board_frame(surface, board)

        clip = surface.get_clip()
        surface.set_clip(board.clip(clip))
        try:
            self.draw_field(surface, board, scale)
        finally:
            # Also when the learner's code fails, so the crash screen and the guide still show.
            surface.set_clip(clip)
        if self.showing_banner():
            self.draw_banner(surface, board)

        ui.text(surface, self.readout(), 16, theme.MUTED, (board.x, board.bottom + 18))
        status = state.status
        self.pause_button.label = {"serve": "Launch", "paused": "Resume"}.get(status, "Pause")
        self.pause_button.enabled = status != "over"
        ui.layout_row([self.pause_button, self.new_button], board.right, board.bottom + 52, align="right")
        self.pause_button.draw(surface)
        self.new_button.draw(surface)

        if self.showing_result():
            badge = "New best" if state.is_record else None
            ui.result_panel(surface, board, "Game over", [self.readout()], str(state.score), badge, self.result_button)
        elif status == "paused":
            ui.result_panel(surface, board, "Paused", ["Press Space or P to go on."], None, None, self.resume_button)

    def draw_field(self, surface: pygame.Surface, board: pygame.Rect, scale: float) -> None:
        surface.blit(field_picture(board.width, board.height), board)

        def at(x: float, y: float) -> tuple[float, float]:
            return board.x + finite(x) * scale, board.y + finite(y) * scale

        def place(brick: Brick) -> tuple[pygame.Rect, pygame.Surface] | None:
            if not isinstance(brick, Brick):
                return None
            left, top = at(brick.x, brick.y)
            right, bottom = at(brick.x + brick.width, brick.y + brick.height)
            spot = pygame.Rect(round(left), round(top), max(1, round(right) - round(left)), max(1, round(bottom) - round(top)))
            if spot.width > board.width * 2 or spot.height > board.height * 2:
                return None
            return spot, brick_picture(int(brick.row), spot.width, spot.height, scale)

        for brick in self.state.bricks:
            placed = place(brick)
            if placed:
                surface.blit(placed[1], placed[0])

        # Broken bricks swell and fade where they were.
        for brick, age in self.bursts:
            placed = place(brick)
            if not placed:
                continue
            spot, picture = placed
            done = ease_out(age / BURST_SECONDS)
            grown = 1 + 0.35 * done
            picture = pygame.transform.smoothscale(picture, (round(spot.width * grown), round(spot.height * grown)))
            picture.set_alpha(round(255 * (1 - done)))
            surface.blit(picture, picture.get_rect(center=spot.center))

        ball = self.state.ball
        if self.state.status == "serve":
            # A short dotted line shows where a waiting ball will go.
            dx = play.launch_side(self.state.paddle) * math.sin(play.LAUNCH_ANGLE)
            dy = -math.cos(play.LAUNCH_ANGLE)
            dot = mix(theme.BOARD, CHALK, 0.7)
            for step in range(5):
                reach = BALL_RADIUS + 8 + step * 7
                pygame.draw.aacircle(surface, dot, at(ball.x + dx * reach, ball.y + dy * reach), 1.25 * scale)

        paddle = play.paddle_rect(self.state.paddle)
        left, top = at(paddle.x, PADDLE_Y)
        picture = paddle_picture(round(PADDLE_WIDTH * scale), round(PADDLE_HEIGHT * scale), scale)
        surface.blit(picture, (round(left), round(top)))

        if self.state.status != "over":
            picture = ball_picture(BALL_RADIUS * scale, 3 * scale)
            x, y = at(ball.x, ball.y)
            surface.blit(picture, picture.get_rect(center=(round(x), round(y))))

    def draw_banner(self, surface: pygame.Surface, board: pygame.Rect) -> None:
        """The number of a new level, over the field until the ball is launched."""
        done = ease_out(self.banner_age / BANNER_SECONDS)
        size = max(24, min(40, round(board.width * 0.045)))
        words = f"Level {self.state.level}"
        picture = ui.font(size, bold=True).render(words, True, CHALK)
        shadow = ui.font(size, bold=True).render(words, True, (0, 0, 0))
        # A soft shadow: shrunk and grown again, which blurs it.
        small = pygame.transform.smoothscale(shadow, (max(1, shadow.get_width() // 4), max(1, shadow.get_height() // 4)))
        shadow = pygame.transform.smoothscale(small, shadow.get_size())
        grown = 0.8 + 0.2 * done
        if grown != 1:
            size_now = (max(1, round(picture.get_width() * grown)), max(1, round(picture.get_height() * grown)))
            picture = pygame.transform.smoothscale(picture, size_now)
            shadow = pygame.transform.smoothscale(shadow, size_now)
        picture.set_alpha(round(255 * done))
        shadow.set_alpha(round(128 * done))
        frame_top = board.y - 10
        top = frame_top + 0.42 * (board.height + 20)
        center = (board.centerx, round(top + size * 0.65))
        surface.blit(shadow, shadow.get_rect(center=(center[0], center[1] + 2)))
        surface.blit(picture, picture.get_rect(center=center))
