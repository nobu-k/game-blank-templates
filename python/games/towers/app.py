"""Towers on the screen: the board, the numbers, the buttons and the animations."""

from __future__ import annotations

import functools
import math
from dataclasses import dataclass
from types import ModuleType

import pygame

from games.shared import theme, ui
from games.shared.app import GameApp
from games.shared.theme import ease_in, ease_in_out, ease_out
from games.towers import saved
from games.towers import state as play
from games.towers.describe import describe_state
from games.towers.model import SIZES, WATCH_SECONDS, GameState

#: How far a disc has to move under the mouse before it counts as dragged.
DRAG_START = 6

#: The base at the bottom and the room at the top, as shares of the height.
BASE = 0.09
TOP = 0.03

#: The narrowest and widest disc, as shares of a peg's third of the width.
NARROWEST = 0.30
WIDEST = 0.94

# The board's own colors, the same as in the web version.
BASE_TOP, BASE_BOTTOM = (59, 85, 104), (40, 60, 75)
POLE = [(0.0, (70, 96, 111)), (0.45, (139, 163, 179)), (1.0, (79, 106, 122))]
KEY_INK = (157, 178, 194)
BLOCKED_AIM = (255, 154, 148)
GOAL = theme.mix(theme.BOARD, theme.WHITE, 0.13)

#: Fill and ink of each disc, from disc 1 up: red, yellow, blue, green,
#: purple, and two mixes for discs 6 and 7.
DISC_COLORS = [
    (theme.RED, theme.RED_INK),
    (theme.YELLOW, theme.YELLOW_INK),
    (theme.BLUE, theme.BLUE_INK),
    (theme.GREEN, theme.GREEN_INK),
    (theme.PURPLE, theme.PURPLE_INK),
    (theme.mix(theme.RED, theme.YELLOW, 0.5), theme.mix(theme.RED_INK, theme.YELLOW_INK, 0.45)),
    (theme.mix(theme.BLUE, theme.GREEN, 0.55), theme.mix(theme.BLUE_INK, theme.GREEN_INK, 0.55)),
]

# How long things take when you play, in seconds. Watch sets its own.
LIFT = 0.14
ACROSS = 0.2
DOWN = 0.16
#: Sliding back after a drag, and rising under the mouse.
SETTLE = 0.18
#: Discs landing on the left peg when a game starts: each, and between two.
DROP_IN = 0.28
DROP_IN_STEP = 0.045
#: The arrows over the pegs a lifted disc may go to bob up and down.
BOB = 0.65
#: The panel at the end waits for the last move to settle.
RESULT_DELAY = 0.5


def disc_colors(disc: int):
    return DISC_COLORS[(disc - 1) % len(DISC_COLORS)] if disc >= 1 else (theme.WHITE_PIECE, theme.WHITE_PIECE_INK)


def brighter(color, amount: float = 1.1):
    return tuple(min(255, round(channel * amount)) for channel in color)


def pole_color(t: float):
    for (start, low), (end, high) in zip(POLE, POLE[1:]):
        if t <= end:
            return theme.mix(low, high, (t - start) / (end - start))
    return POLE[-1][1]


def stadium_span(x: float, width: float, height: float) -> tuple[float, float]:
    """The top and bottom of a stadium (a rectangle whose short sides are half
    circles) at x, from its left edge."""
    r = height / 2
    if x < r:
        reach = math.sqrt(max(0.0, r * r - (r - x) ** 2))
    elif x > width - r:
        reach = math.sqrt(max(0.0, r * r - (x - (width - r)) ** 2))
    else:
        reach = r
    return r - reach, r + reach


@functools.lru_cache(maxsize=64)
def disc_image(width: int, height: int, fill, band: float, bright: bool) -> pygame.Surface:
    """A disc as the web draws it: a stadium of fill, lit along its top edge
    and shaded along its bottom one, band pixels deep."""
    light, dark = theme.mix(fill, theme.WHITE, 0.3), theme.mix(fill, (0, 0, 0), 0.2)
    if bright:
        fill, light, dark = brighter(fill), brighter(light), brighter(dark)

    def draw(big: pygame.Surface, scale: int) -> None:
        w, h, deep = width * scale, height * scale, band * scale
        for x in range(w):
            top, bottom = stadium_span(x + 0.5, w, h)
            middle = (top + bottom) / 2
            for start, end, color in [(top, min(top + deep, middle), light), (top + deep, bottom - deep, fill), (max(bottom - deep, middle), bottom, dark)]:
                if end > start:
                    pygame.draw.line(big, color, (x, round(start)), (x, round(end) - 1))

    return ui.smooth((width, height), draw, background=fill)


@functools.lru_cache(maxsize=16)
def shadow_image(width: int, height: int, drop: int, blur: int, alpha: int) -> pygame.Surface:
    """A soft shadow under a disc, blur pixels wide, drop pixels down."""
    pad = blur + 2
    image = pygame.Surface((width + pad * 2, height + pad * 2 + drop), pygame.SRCALPHA)
    layers = 6
    for index in range(layers):
        grow = blur - blur * 2 * index / layers
        rect = pygame.Rect(0, 0, round(width + grow), round(height + grow))
        rect.center = (pad + width // 2, pad + drop + height // 2)
        layer = pygame.Surface(image.get_size(), pygame.SRCALPHA)
        pygame.draw.rect(layer, (0, 0, 0, round(alpha / layers)), rect, border_radius=rect.height // 2)
        image.blit(layer, (0, 0))
    return image


@functools.lru_cache(maxsize=8)
def pole_image(width: int, height: int) -> pygame.Surface:
    """A pole, lit from the left, with a round top."""

    def draw(big: pygame.Surface, scale: int) -> None:
        w, h = width * scale, height * scale
        r = w / 2
        for x in range(w):
            top = r - math.sqrt(max(0.0, r * r - (x + 0.5 - r) ** 2))
            pygame.draw.line(big, pole_color((x + 0.5) / w), (x, round(top)), (x, h))

    return ui.smooth((width, height), draw, background=POLE[1][1])


@functools.lru_cache(maxsize=8)
def base_image(width: int, height: int) -> pygame.Surface:
    """The base the pegs stand on: dark blue, lighter at the top, round corners."""
    scale = ui.SMOOTH
    big = pygame.Surface((width * scale, height * scale), pygame.SRCALPHA)
    for y in range(height * scale):
        color = theme.mix(BASE_TOP, BASE_BOTTOM, y / max(1, height * scale - 1))
        pygame.draw.line(big, color, (0, y), (width * scale, y))
    pygame.draw.line(big, theme.mix(BASE_TOP, theme.WHITE, 0.14), (6 * scale, 0), ((width - 6) * scale, 0), scale)
    mask = pygame.Surface(big.get_size(), pygame.SRCALPHA)
    pygame.draw.rect(mask, (255, 255, 255, 255), mask.get_rect(), border_radius=6 * scale)
    big.blit(mask, (0, 0), special_flags=pygame.BLEND_RGBA_MIN)
    return ui.scale_down(big, (width, height))


@functools.lru_cache(maxsize=16)
def mark_image(size: int, can_go: bool, color) -> pygame.Surface:
    """An arrow pointing down at a peg the lifted disc may go to, or a cross."""
    lines = [[(5, 8.5), (12, 16), (19, 8.5)]] if can_go else [[(7, 7), (17, 17)], [(17, 7), (7, 17)]]

    def draw(big: pygame.Surface, scale: int) -> None:
        unit = size * scale / 24
        width = 3.5 * unit
        for line in lines:
            points = [(x * unit, y * unit) for x, y in line]
            for a, b in zip(points, points[1:]):
                pygame.draw.line(big, color, a, b, round(width))
            for point in points:
                pygame.draw.circle(big, color, point, width / 2)

    return ui.smooth((size, size), draw, background=color)


class Tween:
    """A number gliding to a new value, the way a CSS transition does."""

    def __init__(self, value: float) -> None:
        self.start = self.end = value
        self.began = self.delay = self.duration = 0.0
        self.ease = ease_out

    def at(self, now: float) -> float:
        t = (now - self.began - self.delay) / self.duration if self.duration > 0 else 1.0
        if t >= 1:
            return self.end
        return self.start + (self.end - self.start) * self.ease(t)

    def to(self, value: float, now: float, duration: float, delay: float = 0.0, ease=ease_out) -> None:
        """Glides from where it is now to value, unless it's going there already."""
        if value == self.end:
            return
        self.start, self.end = self.at(now), value
        self.began, self.delay, self.duration, self.ease = now, delay, duration, ease

    def jump(self, value: float) -> None:
        self.start = self.end = value
        self.duration = 0.0

    def is_moving(self, now: float) -> bool:
        return self.duration > 0 and now < self.began + self.delay + self.duration


@dataclass
class Sprite:
    """Where one disc is drawn: x and y as shares of the board, y from the
    bottom, and a lift in pixels when the mouse points at it."""

    x: Tween
    y: Tween
    rise: Tween
    born: float
    #: How many discs were below it when it appeared.
    level: int


@dataclass(frozen=True)
class Placed:
    key: tuple[int, int, int]
    disc: int
    peg: int
    #: How many discs are below it on its peg.
    level: int
    is_lifted: bool
    is_top: bool


def place_discs(pegs: list[list[int]], tops: list[int], lifted: int | None, round: int) -> list[Placed]:
    """Every disc with its place. Discs are known by their size, so that they
    glide from peg to peg."""
    placed = []
    copies: dict[int, int] = {}
    for peg_number, peg in enumerate(pegs):
        lifted_at = -1
        if peg_number == lifted and tops[peg_number] in peg:
            lifted_at = len(peg) - 1 - peg[::-1].index(tops[peg_number])
        for index, disc in enumerate(peg):
            # Two discs of the same size only come from a mistake, but need keys too.
            copy = copies.get(disc, 0)
            copies[disc] = copy + 1
            is_lifted = index == lifted_at
            below = index - 1 if 0 <= lifted_at < index else index
            placed.append(Placed((round, disc, copy), disc, peg_number, index if is_lifted else below, is_lifted, index == len(peg) - 1))
    return placed


@dataclass
class Press:
    """The mouse button, while it is down on the board."""

    peg: int
    pos: tuple[int, int]
    can_drag: bool
    #: Whether the disc was up already when the press began.
    was_lifted: bool
    is_dragging: bool = False


@dataclass(frozen=True)
class Drag:
    from_: int
    dx: int
    dy: int
    #: The peg under the mouse.
    over: int
    was_lifted: bool


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state: GameState = play.start_game(rules, saved.load_size(), saved.load_best())
        self.clock = 0.0
        self.over_for = 0.0
        self.hovered: int | None = None
        self.press: Press | None = None
        self.drag: Drag | None = None
        self.sprites: dict[tuple[int, int, int], Sprite] = {}
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.size_buttons = [ui.Choice(str(size), lambda size=size: self.new_game(size)) for size in SIZES]
        self.watch_button = ui.Button("Watch", self.start_watch)
        self.restart_button = ui.Button("Restart", self.restart)
        self.pause_button = ui.Button("Pause", self.toggle_pause, primary=True, min_width=ui.text_size("Resume", 16, bold=True)[0] + 32)
        self.stop_button = ui.Button("Stop", self.restart)
        self.result_button = ui.Button("Play again", self.restart, primary=True)

    # Actions

    def set_state(self, state: GameState) -> None:
        before = self.state.best
        self.state = state
        if state.best != before:
            saved.save_best(state.best)

    def pick(self, peg: int) -> None:
        self.set_state(play.pick(self.rules, self.state, peg))

    def drop(self, from_: int, to: int) -> None:
        self.set_state(play.drop(self.rules, self.state, from_, to))

    def let_go(self) -> None:
        self.state = play.let_go(self.state)

    def restart(self) -> None:
        self.state = play.restart(self.rules, self.state)

    def new_game(self, size: int) -> None:
        self.state = play.new_game(self.rules, self.state, size)
        saved.save_size(size)

    def start_watch(self) -> None:
        self.state = play.watch(self.rules, self.state)

    def toggle_pause(self) -> None:
        self.state = play.toggle_pause(self.state)

    def pause(self) -> None:
        self.state = play.toggle_pause(self.state, pause_only=True)

    # What the game looks like now

    @property
    def pegs(self) -> list[list[int]]:
        return self.state.pegs

    def is_watching(self) -> bool:
        return self.state.watch is not None and self.state.watch.ending is None

    def is_over(self) -> bool:
        return play.is_over(self.rules, self.state)

    def is_locked(self) -> bool:
        """Whether the board takes no moves: the game is over, or Watch has it."""
        return self.is_over() or self.state.watch is not None

    def result_shown(self) -> bool:
        return self.is_over() and self.over_for > RESULT_DELAY

    def tops(self) -> list[int]:
        return [play.top_of(self.rules, self.pegs, peg) for peg in range(3)]

    def active(self) -> int | None:
        """The lifted disc's peg, while you can move it."""
        return None if self.is_locked() else self.state.lifted

    def timing(self) -> tuple[float, float, float]:
        """How long a disc takes to go up, across and down."""
        if self.state.watch is None:
            return LIFT, ACROSS, DOWN
        period = WATCH_SECONDS[self.state.size]
        return period * 0.3, period * 0.25, period * 0.25

    def peg_at(self, x: float) -> int:
        rect = self.board_rect
        if rect.width == 0:
            return 0
        return max(0, min(math.floor((x - rect.x) / rect.width * 3), 2))

    # Sizes, as shares of the board

    def unit(self) -> float:
        """The height of one level of discs."""
        return (1 - BASE - TOP) / max(self.state.size + 2, 7)

    @staticmethod
    def peg_x(peg: int) -> float:
        return (peg * 2 + 1) / 6

    def level_y(self, level: float) -> float:
        return BASE + level * self.unit()

    def disc_width(self, disc: int) -> float:
        size = self.state.size
        share = (disc - 1) / (size - 1) if size > 1 else 1
        return (NARROWEST + (WIDEST - NARROWEST) * max(0.0, min(share, 1.0))) / 3

    def at(self, x: float, y: float) -> tuple[float, float]:
        """A point on the screen from shares of the board, y from the bottom."""
        rect = self.board_rect
        return rect.x + x * rect.width, rect.bottom - y * rect.height

    # Input

    def buttons(self) -> list[ui.Button]:
        actions = [self.pause_button, self.stop_button] if self.is_watching() else [self.watch_button, self.restart_button]
        buttons = [*self.size_buttons, *actions]
        if self.result_shown():
            buttons.append(self.result_button)
        return buttons

    def handle_event(self, event: pygame.event.Event) -> None:
        if any(button.handle(event) for button in self.buttons()):
            return
        if event.type == pygame.MOUSEMOTION:
            self.mouse_moved(event.pos)
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            self.mouse_down(event.pos)
        elif event.type == pygame.MOUSEBUTTONUP and event.button == 1:
            self.mouse_up(event.pos)
        elif event.type == pygame.WINDOWLEAVE:
            self.hovered = None
        elif event.type == pygame.WINDOWFOCUSLOST:
            # Leaving the window pauses Watch, so it doesn't play on unseen.
            self.pause()
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.mod & (pygame.KMOD_CTRL | pygame.KMOD_ALT | pygame.KMOD_META):
            return
        keys = {pygame.K_1: 0, pygame.K_2: 1, pygame.K_3: 2, pygame.K_KP1: 0, pygame.K_KP2: 1, pygame.K_KP3: 2}
        if event.key in keys:
            self.pick(keys[event.key])
        elif event.key == pygame.K_ESCAPE:
            self.let_go()
        elif event.key in (pygame.K_p, pygame.K_SPACE) and self.is_watching():
            self.toggle_pause()

    def mouse_moved(self, pos: tuple[int, int]) -> None:
        self.hovered = self.peg_at(pos[0]) if self.board_rect.collidepoint(pos) else None
        press = self.press
        if press is None or not press.can_drag:
            return
        dx, dy = pos[0] - press.pos[0], pos[1] - press.pos[1]
        if not press.is_dragging and math.hypot(dx, dy) < DRAG_START:
            return
        if not press.is_dragging:
            press.is_dragging = True
            if not press.was_lifted:
                self.pick(press.peg)
        self.drag = Drag(press.peg, dx, dy, self.peg_at(pos[0]), press.was_lifted)

    def mouse_down(self, pos: tuple[int, int]) -> None:
        if not self.board_rect.collidepoint(pos):
            return
        peg = self.peg_at(pos[0])
        lifted = self.state.lifted
        can_drag = not self.is_locked() and self.tops()[peg] > 0 and (lifted is None or lifted == peg)
        self.press = Press(peg, pos, can_drag, lifted == peg)

    def mouse_up(self, pos: tuple[int, int]) -> None:
        press, self.press = self.press, None
        if press is None:
            return
        if press.is_dragging:
            self.settle_dragged()
            self.drag = None
            self.drop(press.peg, self.peg_at(pos[0]))
        else:
            self.pick(press.peg)

    def settle_dragged(self) -> None:
        """Puts the dragged disc where the mouse let go of it, to glide on from there."""
        drag = self.drag
        if drag is None:
            return
        for placed in self.placed():
            sprite = self.sprites.get(placed.key)
            if sprite and placed.peg == drag.from_ and placed.is_lifted:
                rect = self.board_rect
                sprite.x.jump(sprite.x.at(self.clock) + drag.dx / max(1, rect.width))
                sprite.y.jump(self.dragged_y(placed, drag) - drag.dy / max(1, rect.height))

    def dragged_y(self, placed: Placed, drag: Drag) -> float:
        """Where a dragged disc is, before the mouse moves it: lifted if it was
        up already, or at its place on the peg."""
        return self.level_y(self.state.size + 1) if drag.was_lifted else self.level_y(placed.level)

    # Animation

    def placed(self) -> list[Placed]:
        return place_discs(self.pegs, self.tops(), self.state.lifted, self.state.round)

    def update(self, seconds: float) -> None:
        self.clock += seconds
        if self.is_watching():
            self.set_state(play.advance_watch(self.rules, self.state, seconds))
        now = self.clock
        lift, across, down = self.timing()
        last = self.state.last
        pointed = self.pointed()
        alive = {}
        for placed in self.placed():
            x = self.peg_x(placed.peg)
            y = self.level_y(self.state.size + 1 if placed.is_lifted else placed.level)
            sprite = self.sprites.get(placed.key)
            if sprite is None:
                sprite = Sprite(Tween(x), Tween(y), Tween(0.0), now, placed.level)
            alive[placed.key] = sprite
            is_dragged = self.drag is not None and self.drag.from_ == placed.peg and placed.is_lifted
            if is_dragged:
                sprite.x.jump(x)
                sprite.y.jump(self.dragged_y(placed, self.drag))
                continue
            is_landing = (
                last is not None and last.kind == "moved" and not last.is_dragged and last.disc == placed.disc
                and last.move is not None and last.move.to == placed.peg and placed.is_top
            )
            sprite.x.to(x, now, across, ease=ease_in_out)
            if is_landing:
                sprite.y.to(y, now, down, delay=across, ease=ease_in)
            else:
                sprite.y.to(y, now, lift)
            height = self.unit() * 0.9 * self.board_rect.height
            sprite.rise.to(0.12 * height if placed.is_top and placed.peg == pointed else 0.0, now, SETTLE)
        self.sprites = alive
        self.over_for = self.over_for + seconds if self.is_over() else 0.0

    def pointed(self) -> int | None:
        """The peg whose top disc the mouse points at, ready to be lifted."""
        hovered = self.hovered
        if self.is_locked() or self.state.lifted is not None or hovered is None or self.tops()[hovered] <= 0:
            return None
        return hovered

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        state = self.state
        best = state.best.get(state.size)
        fewest = self.rules.fewest_moves(state.size)
        stats = [("Moves", str(state.moves)), ("Fewest", str(fewest)), ("Best", str(best) if best else "–")]
        # The board is twice as wide as it is tall, and gets the room the header
        # and the controls leave.
        width = max(320, min(748, rect.width - 20, (rect.height - 66 - 14 - 20 - 112) * 2))
        width -= width % 2
        column = pygame.Rect(0, 0, width + 20, rect.height)
        column.midtop = rect.midtop
        top = ui.header(surface, column, "Towers", stats) + 14
        self.board_rect = pygame.Rect(column.x + 10, top + 10, width, width // 2)
        frame = ui.board_frame(surface, self.board_rect).inflate(20, 20)
        self.draw_board(surface)

        ui.text(surface, describe_state(self.rules, state), 16, theme.MUTED, (frame.x, frame.bottom + 10), wrap=frame.width)
        controls_y = frame.bottom + 72
        ui.choice_row(surface, "Discs", self.size_buttons, frame.x, controls_y, selected=SIZES.index(state.size) if state.size in SIZES else None)
        if self.is_watching():
            self.pause_button.label = "Resume" if state.watch.is_paused else "Pause"
            actions = [self.pause_button, self.stop_button]
        else:
            self.restart_button.enabled = state.moves > 0 or state.watch is not None
            actions = [self.watch_button, self.restart_button]
        ui.layout_row(actions, frame.right, controls_y, align="right")
        for button in actions:
            button.draw(surface)

        if self.result_shown():
            moves = state.moves
            if state.watch is not None:
                line = "That was the solver. Now you try!"
            elif moves <= fewest:
                line = "The fewest moves there can be."
            else:
                line = f"It can be done in {fewest}."
            self.result_button.label = "Your turn" if state.watch is not None else "Play again"
            badge = "New best" if state.is_record else None
            unit = "move" if moves == 1 else "moves"
            ui.result_panel(surface, self.board_rect, str(self.rules.rating(moves, state.size)), [line], str(moves), badge, self.result_button, unit=unit)

    def draw_board(self, surface: pygame.Surface) -> None:
        rect = self.board_rect
        width, height = rect.width, rect.height
        size = self.state.size
        unit = self.unit()
        pegs = self.pegs
        tops = self.tops()

        # The base, with each peg's key on it.
        base = pygame.Rect(rect.x + round(width * 0.015), 0, round(width * 0.97), round(height * 0.08))
        base.bottom = rect.bottom - round(height * 0.01)
        surface.blit(base_image(base.width, base.height), base)
        key_size = round(max(10, min(height * 0.055, 15)))
        for peg in range(3):
            ui.text(surface, str(peg + 1), key_size, KEY_INK, (round(self.at(self.peg_x(peg), 0)[0]), base.centery), "center", bold=True)

        # Where the tower has to go: outlines on the right peg.
        for level in range(size):
            goal = self.disc_rect(self.peg_x(2), self.level_y(level), size - level)
            # Just inside the disc's place, so a disc there hides it whole.
            ui.dashed_stadium(surface, GOAL, goal.inflate(-2, -2), 2, 6, 4)

        # The poles.
        pole_width = round(max(6, min(width * 0.015, 12)))
        pole_height = round((size + 0.6) * unit * height)
        for peg in range(3):
            x, y = self.at(self.peg_x(peg), BASE)
            surface.blit(pole_image(pole_width, pole_height), (round(x - pole_width / 2), round(y) - pole_height))

        # Over the other pegs while a disc is up: an arrow where it may land,
        # a cross where it may not.
        active = self.active()
        if active is not None:
            aim = self.drag.over if self.drag else self.hovered
            mark = max(8, round(unit * 0.8 * height))
            bob = (self.clock / BOB) % 2
            bob = ease_in_out(bob if bob <= 1 else 2 - bob)
            for peg in range(3):
                if peg == active:
                    continue
                can_go = play.can_move(self.rules, pegs, active, peg)
                color = (theme.WHITE if peg == aim else theme.GREEN) if can_go else (BLOCKED_AIM if peg == aim else theme.RED)
                x, y = self.at(self.peg_x(peg), self.level_y(len(pegs[peg]) + 0.2))
                y += bob * 0.18 * mark if can_go else 0
                surface.blit(mark_image(mark, can_go, color), (round(x - mark / 2), round(y) - mark))

        # The discs: the ones that stay put first, then the lifted and dragged ones.
        placed = self.placed()
        drawn = [each for each in placed if not each.is_lifted] + [each for each in placed if each.is_lifted]
        for each in drawn:
            self.draw_disc(surface, each, tops)

    def disc_rect(self, x: float, y: float, disc: int) -> pygame.Rect:
        """A disc's place: x its middle and y its bottom, as shares of the board."""
        rect = self.board_rect
        width = round(self.disc_width(disc) * rect.width)
        height = round(self.unit() * 0.9 * rect.height)
        left, bottom = self.at(x, y)
        return pygame.Rect(round(left - width / 2), round(bottom) - height, width, height)

    def draw_disc(self, surface: pygame.Surface, placed: Placed, tops: list[int]) -> None:
        sprite = self.sprites.get(placed.key)
        if sprite is None:
            return
        now = self.clock
        drag = self.drag
        is_dragged = drag is not None and drag.from_ == placed.peg and placed.is_lifted
        place = self.disc_rect(sprite.x.at(now), sprite.y.at(now), placed.disc)
        place.y -= round(sprite.rise.at(now))
        if is_dragged:
            place.move_ip(drag.dx, drag.dy)
        # Discs land on the left peg one after another when a game starts.
        t = (now - sprite.born - sprite.level * DROP_IN_STEP) / DROP_IN
        if t <= 0:
            return
        shown = ease_out(t)
        place.y -= round((1 - shown) * 0.6 * place.height)
        opacity = round(255 * shown)

        fill, ink = disc_colors(placed.disc)
        is_lifted = placed.is_lifted and not (is_dragged and not drag.was_lifted)
        if is_dragged or is_lifted:
            drop, blur = (8, 8) if is_dragged else (6, 6)
            shadow = shadow_image(place.width, place.height, drop, blur, 128 if is_dragged else 115)
            if opacity < 255:
                shadow = shadow.copy()
                shadow.set_alpha(opacity)
            surface.blit(shadow, (place.x - blur - 2, place.y - blur - 2))
        bright = placed.is_top and placed.peg == self.pointed()
        image = disc_image(place.width, place.height, fill, self.unit() * 0.12 * self.board_rect.height, bright)
        number = ui.font(max(8, round(self.unit() * 0.52 * self.board_rect.height)), True).render(str(placed.disc), True, brighter(ink) if bright else ink)
        if opacity < 255:
            image, number = image.copy(), number.copy()
            image.set_alpha(opacity)
            number.set_alpha(opacity)
        surface.blit(image, place)
        surface.blit(number, number.get_rect(center=place.center))
