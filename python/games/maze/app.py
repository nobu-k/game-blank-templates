"""Maze on the screen: the maze, the numbers, the buttons, the keyboard and
the mouse. Every rule comes from self.rules, so this runs on a learner's
functions too."""

from __future__ import annotations

import math
import random
from types import ModuleType

import pygame

from games.maze import pictures
from games.maze import state as play
from games.maze.mazes import is_on_maze, watched
from games.maze.model import DIRECTIONS, SIZE_NAMES, SIZES, SQUARES, BestTimes, Cell, GameState
from games.shared import storage, theme, ui
from games.shared.app import GameApp

BEST_KEY = "maze.best"
SIZE_KEY = "maze.size"

#: The arrow keys, and W A S D by their place on the keyboard, so they work on any layout.
ARROWS = {pygame.K_UP: "up", pygame.K_DOWN: "down", pygame.K_LEFT: "left", pygame.K_RIGHT: "right"}
LETTERS = {pygame.KSCAN_W: "up", pygame.KSCAN_S: "down", pygame.KSCAN_A: "left", pygame.KSCAN_D: "right"}
#: For key events without a scancode.
LETTER_KEYS = {pygame.K_w: "up", pygame.K_s: "down", pygame.K_a: "left", pygame.K_d: "right"}
SKIP_KEYS = (pygame.K_SPACE, pygame.K_RETURN, pygame.K_KP_ENTER, pygame.K_ESCAPE)
ENTER_KEYS = (pygame.K_RETURN, pygame.K_KP_ENTER)

#: Room around the squares for the outer walls, in squares.
PAD = 0.12
#: The frame around the squares, in pixels, and the widest the frame gets.
FRAME = 10
MOST = 608
#: The marker glides to its next square in this long, and shakes for this long at a wall.
GLIDE_SECONDS = 0.08
NUDGE_SECONDS = 0.18
RESULT_DELAY = 0.5

#: From the middle of a square to the middle of its side in each direction.
SIDES = {"up": (0, -0.5), "right": (0.5, 0), "down": (0, 0.5), "left": (-0.5, 0)}


def load_best() -> BestTimes:
    stored = storage.load(BEST_KEY, None)
    best: BestTimes = {size: None for size in SIZES}
    if isinstance(stored, dict):
        for size in SIZES:
            seconds = stored.get(size)
            if isinstance(seconds, (int, float)) and not isinstance(seconds, bool) and seconds > 0:
                best[size] = float(seconds)
    return best


def load_size() -> str:
    stored = storage.load(SIZE_KEY, "small")
    return stored if stored in SIZES else "small"


def format_time(seconds: float) -> str:
    """Seconds as minutes, seconds and tenths, such as 1:05.3."""
    tenths = math.floor(seconds * 10 + 1e-6)
    minutes = tenths // 600
    return f"{minutes}:{(tenths % 600) / 10:04.1f}"


def count(amount: int, noun: str) -> str:
    return f"{amount} {noun}{'' if amount == 1 else 's'}"


def describe(state: GameState, is_off_maze: bool, is_dead_end: bool, way: list[Cell]) -> str:
    """What is going on, in words, under the maze."""
    status, bump = state.status, state.bump
    if status == "carving":
        return "Carving a new maze… Press any arrow key or click it to skip."
    if status == "won":
        return f"You made it in {format_time(state.seconds)}!"
    if is_off_maze:
        return "You’re outside the maze!"
    if bump and bump.kind == "wall":
        return "A wall is in the way."
    if bump and bump.kind == "edge":
        return "That’s the edge of the maze."
    if bump and bump.kind == "far":
        return "Click a square right next to you."
    if state.show_way:
        return f"The exit is {count(len(way) - 1, 'step')} away." if way else "No way to the exit found."
    if is_dead_end:
        return "A dead end. Turn back!"
    if status == "ready":
        return "Walk to the flag with the arrow keys or W A S D."
    return "Hold an arrow key to keep walking."


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.random = random.Random()
        self.state: GameState = play.start_round(rules, load_size(), load_best(), True, 0, self.random.random)
        self.saved_best = self.state.best
        #: Keys held down, so a key's repeats can be told from a new press.
        self.keys_down: set[int] = set()
        #: A press on the maze: where it started, and whether it has walked or skipped since.
        self.drag: list | None = None
        self.mouse: tuple[int, int] | None = None
        self.over_for = 0.0
        #: Where the marker is drawn, in squares, gliding from where it was to the player.
        self.glide_from = (float(self.state.player.col), float(self.state.player.row))
        self.glide_to = self.state.player
        self.glide_age = GLIDE_SECONDS
        self.shown_round = self.state.round
        #: The last bump the marker shook for, and how long ago.
        self.nudge: tuple[str | None, float] = (None, NUDGE_SECONDS)
        self.nudged = 0
        self.way_for: tuple | None = None
        self.way: list[Cell] = []
        self.walls_for: tuple | None = None
        self.walls_image: pygame.Surface | None = None
        self.frame_rect = pygame.Rect(0, 0, 0, 0)
        self.squares_rect = pygame.Rect(0, 0, 0, 0)
        self.unit = 1.0
        self.size_buttons = [ui.Choice(SIZE_NAMES[size], lambda size=size: self.new_round(size)) for size in SIZES]
        self.way_button = ui.Button("Show way", self.toggle_way)
        self.new_button = ui.Button("New maze", lambda: self.new_round(self.state.size))
        self.result_button = ui.Button("New maze", lambda: self.new_round(self.state.size), primary=True)

    # Actions

    def new_round(self, size: str) -> None:
        self.state = play.new_round(self.rules, self.state, size, True, self.random.random)
        storage.save(SIZE_KEY, size)

    def toggle_way(self) -> None:
        self.state = play.toggle_way(self.state)

    def showing_result(self) -> bool:
        return self.state.status == "won" and self.over_for >= RESULT_DELAY

    # Input

    def cell_at(self, pos: tuple[int, int]) -> Cell:
        return Cell(
            math.floor((pos[0] - self.squares_rect.x) / self.unit - PAD),
            math.floor((pos[1] - self.squares_rect.y) / self.unit - PAD),
        )

    def handle_event(self, event: pygame.event.Event) -> None:
        buttons = [*self.size_buttons, self.way_button, self.new_button]
        if self.showing_result():
            buttons.append(self.result_button)
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.KEYDOWN:
            self.handle_key(event)
        elif event.type == pygame.KEYUP:
            self.keys_down.discard(self.key_id(event))
            direction = self.direction_of(event)
            if direction:
                self.state = play.release(self.state, direction)
        elif event.type in (pygame.WINDOWFOCUSLOST, pygame.WINDOWMINIMIZED):
            self.keys_down.clear()
            self.state = play.release_all(self.state)
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            if self.squares_rect.collidepoint(event.pos):
                # A press during the carving only skips it.
                carving = self.state.status == "carving"
                self.drag = [event.pos[0], event.pos[1], carving]
                if carving:
                    self.state = play.skip(self.state)
        elif event.type == pygame.MOUSEMOTION:
            self.mouse = event.pos
            if self.drag and event.buttons[0]:
                self.handle_drag(event.pos)
        elif event.type == pygame.MOUSEBUTTONUP and event.button == 1:
            drag, self.drag = self.drag, None
            if drag and not drag[2]:
                self.state = play.walk_to(self.rules, self.state, self.cell_at(event.pos))

    def handle_drag(self, pos: tuple[int, int]) -> None:
        """One step for about every square the mouse moves while held down."""
        start_x, start_y, _ = self.drag
        reach = min(44.0, max(14.0, self.unit * 0.75))
        dx, dy = pos[0] - start_x, pos[1] - start_y
        is_sideways = abs(dx) >= abs(dy)
        distance = dx if is_sideways else dy
        steps = min(3, math.floor(abs(distance) / reach))
        if steps == 0:
            return
        if is_sideways:
            direction = "right" if distance > 0 else "left"
        else:
            direction = "down" if distance > 0 else "up"
        for _ in range(steps):
            self.state = play.step(self.rules, self.state, direction)
        # Measure on from here, so a long drag keeps walking.
        walked = math.copysign(steps * reach, distance)
        self.drag = [start_x + walked if is_sideways else pos[0], pos[1] if is_sideways else start_y + walked, True]

    @staticmethod
    def key_id(event: pygame.event.Event) -> int:
        scancode = getattr(event, "scancode", 0)
        return scancode if scancode else event.key

    @staticmethod
    def direction_of(event: pygame.event.Event) -> str | None:
        if event.key in ARROWS:
            return ARROWS[event.key]
        scancode = getattr(event, "scancode", 0)
        return LETTERS.get(scancode) if scancode else LETTER_KEYS.get(event.key)

    def handle_key(self, event: pygame.event.Event) -> None:
        key_id = self.key_id(event)
        repeat = key_id in self.keys_down
        self.keys_down.add(key_id)
        if event.mod & (pygame.KMOD_CTRL | pygame.KMOD_ALT | pygame.KMOD_META):
            return
        direction = self.direction_of(event)
        status = self.state.status
        if direction:
            # Holding a key walks on by itself, at its own pace.
            if not repeat:
                self.state = play.press(self.rules, self.state, direction)
        elif status == "carving" and event.key in SKIP_KEYS:
            self.state = play.skip(self.state)
        elif status == "won" and event.key in ENTER_KEYS:
            self.new_round(self.state.size)

    # Time

    def update(self, seconds: float) -> None:
        self.state = play.advance(self.rules, self.state, seconds)
        state = self.state
        self.over_for = self.over_for + seconds if state.status == "won" else 0.0
        if state.best != self.saved_best:
            storage.save(BEST_KEY, state.best)
            self.saved_best = state.best
        # The marker glides to a new square, and jumps to the start of a new round.
        if state.round != self.shown_round:
            self.shown_round = state.round
            self.glide_from, self.glide_to, self.glide_age = (float(state.player.col), float(state.player.row)), state.player, GLIDE_SECONDS
        elif state.player != self.glide_to:
            self.glide_from, self.glide_to, self.glide_age = self.marker_place(), state.player, 0.0
        else:
            self.glide_age += seconds
        bump = state.bump
        if bump and bump.count != self.nudged:
            self.nudged = bump.count
            self.nudge = (bump.direction, 0.0)
        else:
            self.nudge = (self.nudge[0], self.nudge[1] + seconds)
        if bump is None:
            self.nudged = 0

    def marker_place(self) -> tuple[float, float]:
        """Where the marker is now, in squares, on its way to the player."""
        t = min(1.0, self.glide_age / GLIDE_SECONDS)
        to = self.glide_to
        return (self.glide_from[0] + (to.col - self.glide_from[0]) * t, self.glide_from[1] + (to.row - self.glide_from[1]) * t)

    def nudge_offset(self) -> tuple[float, float]:
        """How far the marker is pushed toward a wall it bumped into, in squares."""
        direction, age = self.nudge
        if direction not in SIDES or age >= NUDGE_SECONDS:
            return (0.0, 0.0)
        progress = age / NUDGE_SECONDS
        amount = theme.ease_out(progress / 0.4) if progress < 0.4 else 1 - theme.ease_out((progress - 0.4) / 0.6)
        dx, dy = SIDES[direction]
        return (dx * 2 * 0.12 * amount, dy * 2 * 0.12 * amount)

    # What the screen shows

    def current_way(self) -> list[Cell]:
        """The way to the exit while Show way is on, worked out again only when you move."""
        state = self.state
        if not state.show_way or not play.is_walking(state) or not is_on_maze(state.maze, state.player):
            self.way_for, self.way = None, []
            return self.way
        squares = SQUARES[state.size]
        key = (state.maze, state.player, state.round)
        if self.way_for is None or self.way_for[0] is not state.maze or self.way_for[1:] != key[1:]:
            way = self.rules.shortest_way(watched(state.maze), state.player, Cell(squares - 1, squares - 1))
            self.way = [play.as_cell(cell, "shortest_way") for cell in way]
            self.way_for = key
        return self.way

    def hovered_direction(self) -> str | None:
        """The way to the square under the mouse, if a click there takes you one step."""
        state = self.state
        if self.mouse is None or not self.squares_rect.collidepoint(self.mouse) or not play.is_walking(state):
            return None
        direction = self.rules.direction_to(state.player, self.cell_at(self.mouse))
        if direction not in DIRECTIONS:
            return None
        if is_on_maze(state.maze, state.player) and not self.rules.can_step(state.maze, state.player, direction):
            return None
        return direction

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        state = self.state
        squares = SQUARES[state.size]
        best = state.best.get(state.size)
        stats = [
            ui.Stat("Time", format_time(state.seconds)),
            ui.Stat("Steps", str(state.steps)),
            ui.Stat("Best", "–" if best is None else format_time(best)),
        ]

        # The frame as big as fits, with the controls in one row under it, or two.
        size_width = ui.text_size("Size", 16)[0] + 10 + sum(button.width() for button in self.size_buttons) + 6 * (len(self.size_buttons) - 1)
        actions_width = self.way_button.width() + 8 + self.new_button.width()
        side = min(MOST, rect.width, rect.height - 66 - 10 - 82)
        two_rows = size_width + 16 + actions_width > side
        if two_rows:
            side = min(side, rect.height - 66 - 10 - 130)
        side = max(160, side)
        left = rect.centerx - side // 2
        top = ui.header(surface, pygame.Rect(left, rect.y, side, 66), "Maze", stats) + 10
        self.frame_rect = pygame.Rect(left, top, side, side)
        self.squares_rect = ui.board_frame(surface, self.frame_rect.inflate(-2 * FRAME, -2 * FRAME), FRAME)
        self.unit = self.squares_rect.width / (squares + 2 * PAD)

        way = self.current_way()
        openings = play.openings(self.rules, state)
        is_off_maze = not is_on_maze(state.maze, state.player)
        clip = surface.get_clip()
        surface.set_clip(self.squares_rect.clip(clip))
        try:
            self.draw_maze(surface, squares, way, openings)
        finally:
            # Also when the learner's code fails, so the crash screen and the guide still show.
            surface.set_clip(clip)

        readout = describe(state, is_off_maze, play.is_dead_end(self.rules, state), way)
        ui.text(surface, readout, 16, theme.MUTED, (left, self.frame_rect.bottom + 10))
        y = self.frame_rect.bottom + 10 + 22 + 10
        ui.choice_row(surface, "Size", self.size_buttons, left, y, selected=SIZES.index(state.size))
        self.way_button.selected = state.show_way
        self.way_button.enabled = play.is_walking(state)
        if two_rows:
            ui.layout_row([self.way_button, self.new_button], left, y + 48)
        else:
            ui.layout_row([self.way_button, self.new_button], self.frame_rect.right, y, align="right")
        self.way_button.draw(surface)
        self.new_button.draw(surface)

        if self.showing_result():
            notes = ["You used Show way, so this time", "doesn’t count for Best."] if state.helped else []
            badge = "New best" if state.is_record else None
            ui.result_panel(
                surface,
                self.frame_rect,
                "You made it!",
                [count(state.steps, "step")],
                format_time(state.seconds),
                badge,
                buttons=[self.result_button],
                notes=notes,
            )

    def place(self, col: float, row: float) -> tuple[float, float]:
        """A point of the maze on the screen, from its column and row (in squares)."""
        return (self.squares_rect.x + (PAD + col) * self.unit, self.squares_rect.y + (PAD + row) * self.unit)

    def square(self, col: int, row: int, inset: float = 0.0) -> pygame.Rect:
        x0, y0 = self.place(col + inset, row + inset)
        x1, y1 = self.place(col + 1 - inset, row + 1 - inset)
        return pygame.Rect(round(x0), round(y0), round(x1) - round(x0), round(y1) - round(y0))

    def blit_centered(self, surface: pygame.Surface, image: pygame.Surface, x: float, y: float) -> None:
        surface.blit(image, image.get_rect(center=(round(x), round(y))))

    def draw_maze(self, surface: pygame.Surface, squares: int, way: list[Cell], openings: list[str]) -> None:
        state = self.state
        carving = state.carving
        unit = round(self.unit, 2)

        if carving:
            for row, line in enumerate(carving.carved):
                for col, is_carved in enumerate(line):
                    if not is_carved:
                        surface.fill(pictures.ROCK, self.square(col, row))
            # The stack goes from square to square next to it, so its lines go straight across or down.
            points = [self.place(cell.col + 0.5, cell.row + 0.5) for cell in carving.stack]
            for start, end in zip(points, points[1:]):
                pictures.line(surface, pictures.DIG, start, end, 0.22 * self.unit)
        else:
            for row, line in enumerate(state.trail):
                for col, is_visited in enumerate(line):
                    if is_visited:
                        surface.fill(pictures.TRAIL, self.square(col, row))

        exit_image = pictures.exit_flag(unit)
        surface.blit(exit_image, self.place(squares - 1, squares - 1))

        if way:
            dot = pictures.way_dot(unit)
            for index in range(len(way) - 1):
                a, b = way[index], way[index + 1]
                for half in (0, 0.5):
                    if index == 0 and half == 0:
                        continue
                    x, y = self.place(a.col + 0.5 + (b.col - a.col) * half, a.row + 0.5 + (b.row - a.row) * half)
                    self.blit_centered(surface, dot, x, y)

        shown = carving.maze if carving else state.maze
        self.draw_walls(surface, shown, squares)

        direction = None if carving else self.hovered_direction()
        if direction and self.mouse:
            hovered = self.cell_at(self.mouse)
            box = self.square(hovered.col, hovered.row, 0.1)
            veil = pygame.Surface(box.size, pygame.SRCALPHA)
            veil.fill((255, 255, 255, 20))
            pygame.draw.rect(veil, (255, 255, 255, 115), veil.get_rect(), max(1, round(0.04 * self.unit)))
            surface.blit(veil, box)

        player = state.player
        for side in openings:
            dx, dy = SIDES[side]
            # Just past the side, in the square it leads to.
            x, y = self.place(player.col + 0.5 + dx * 1.36, player.row + 0.5 + dy * 1.36)
            self.blit_centered(surface, pictures.opening(unit, side), x, y)

        if carving and carving.stack:
            dig = carving.stack[-1]
            self.blit_centered(surface, pictures.digger(unit), *self.place(dig.col + 0.5, dig.row + 0.5))
        elif not carving:
            col, row = self.marker_place()
            dx, dy = self.nudge_offset()
            self.blit_centered(surface, pictures.marker(unit), *self.place(col + 0.5 + dx, row + 0.5 + dy))

    def draw_walls(self, surface: pygame.Surface, maze, squares: int) -> None:
        """Every wall as a line with round ends. A wall two squares share is drawn twice, on top of itself."""
        key = (self.squares_rect.size, squares)
        if self.walls_for is None or self.walls_for[0] is not maze or self.walls_for[1] != key:
            image = pygame.Surface(self.squares_rect.size, pygame.SRCALPHA)
            width = pictures.wall_width(squares) * self.unit
            origin = self.squares_rect.topleft

            def at(col: float, row: float) -> tuple[float, float]:
                x, y = self.place(col, row)
                return (x - origin[0], y - origin[1])

            for row, line in enumerate(maze):
                if not isinstance(line, list):
                    continue
                for col, walls in enumerate(line):
                    if not isinstance(walls, dict):
                        continue
                    if walls.get("up"):
                        pictures.line(image, pictures.WALL, at(col, row), at(col + 1, row), width)
                    if walls.get("right"):
                        pictures.line(image, pictures.WALL, at(col + 1, row), at(col + 1, row + 1), width)
                    if walls.get("down"):
                        pictures.line(image, pictures.WALL, at(col, row + 1), at(col + 1, row + 1), width)
                    if walls.get("left"):
                        pictures.line(image, pictures.WALL, at(col, row), at(col, row + 1), width)
            self.walls_for, self.walls_image = (maze, key), image
        surface.blit(self.walls_image, self.squares_rect)
