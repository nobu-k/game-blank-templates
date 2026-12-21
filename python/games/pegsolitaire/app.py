"""Peg Solitaire on the screen: the board, the numbers, the buttons and the animations."""

from __future__ import annotations

import functools
import math
from dataclasses import dataclass
from types import ModuleType

import pygame

from games.pegsolitaire import state as play
from games.pegsolitaire.model import CENTER, SIZE, Board, Cell
from games.shared import storage, theme, ui
from games.shared.app import GameApp
from games.shared.theme import ease_in, ease_in_out

BEST_KEY = "pegsolitaire.best"
ARROWS = {pygame.K_LEFT: (-1, 0), pygame.K_RIGHT: (1, 0), pygame.K_UP: (0, -1), pygame.K_DOWN: (0, 1)}
#: How far a peg has to move under the mouse before it counts as dragged.
DRAG_START = 6

# The board's own colors, the same as in the web version.
PLATE = (33, 53, 71)
HOLE = (11, 21, 29)
#: The peg's shine, from the bright spot near its top left to its far edge.
SHINE = [(0.0, (255, 210, 206)), (0.07, (255, 210, 206)), (0.2, (255, 139, 131)), (0.46, theme.RED), (1.0, (181, 48, 42))]

# Sizes, as parts of one square of the board.
HOLE_RADIUS = 0.22
PEG_RADIUS = 0.36
CENTER_RING = HOLE_RADIUS * 1.52
TARGET_RING = HOLE_RADIUS * 1.68
TARGET_DOT = 0.089

# Scales of a peg: picked, and while it's dragged.
PICKED = 1.12
DRAGGED = 1.22

# How long things take, in seconds.
HOP = 0.3
DROP = 0.16
GONE_DELAY = 0.09
GONE = 0.26
BACK = 0.24
PULSE = 0.9
GROW = 0.12


def load_best() -> int | None:
    """The fewest pegs left at the end of a game, saved earlier, or None."""
    stored = storage.load(BEST_KEY, None)
    if isinstance(stored, int) and not isinstance(stored, bool) and stored > 0:
        return stored
    return None


def save_best(best: int | None) -> None:
    if best is not None:
        storage.save(BEST_KEY, best)


def name(cell: Cell) -> str:
    return f"row {cell.row + 1}, column {cell.col + 1}"


def shine(t: float):
    """The color of a peg at t, from its bright spot (0) to its far edge (1)."""
    for (start, low), (end, high) in zip(SHINE, SHINE[1:]):
        if t <= end:
            return theme.mix(low, high, (t - start) / (end - start) if end > start else 1)
    return SHINE[-1][1]


@functools.lru_cache(maxsize=64)
def peg_face(diameter: int) -> pygame.Surface:
    """A peg seen from above: a red ball lit from the top left."""
    face = pygame.Surface((diameter, diameter), pygame.SRCALPHA)
    spot = (diameter * 0.34, diameter * 0.3)
    far = math.hypot(diameter - spot[0], diameter - spot[1])
    steps = max(24, diameter)
    for index in range(steps, 0, -1):
        t = index / steps
        pygame.draw.circle(face, shine(t), spot, far * t + 1)
    mask = pygame.Surface((diameter, diameter), pygame.SRCALPHA)
    pygame.draw.aacircle(mask, (255, 255, 255, 255), (diameter / 2, diameter / 2), diameter / 2)
    face.blit(mask, (0, 0), special_flags=pygame.BLEND_RGBA_MIN)
    return face


@functools.lru_cache(maxsize=256)
def peg_image(diameter: int, ring: bool, cross: bool, lifted: bool) -> pygame.Surface:
    """A peg with its shadow, in the middle of a square with room around it.
    ring is the white ring of a picked peg; cross marks the peg a jump would
    take; a lifted peg casts a longer shadow."""
    diameter = max(4, diameter)
    pad = diameter // 2
    total = diameter + pad * 2
    image = pygame.Surface((total, total), pygame.SRCALPHA)
    middle = total / 2
    radius = diameter / 2
    # A soft shadow below the peg.
    drop, blur = (8, 10) if lifted else (3, 4)
    shadow = pygame.Surface((total, total), pygame.SRCALPHA)
    layers = 6
    for index in range(layers):
        reach = radius + blur / 2 - blur * index / layers
        pygame.draw.circle(shadow, (0, 0, 0, round(128 / layers)), (middle, middle + drop), max(1.0, reach))
    image.blit(shadow, (0, 0))
    image.blit(peg_face(diameter), (pad, pad))
    if ring:
        pygame.draw.aacircle(image, theme.WHITE, (middle, middle), radius + 3, 3)
    if cross:
        unit = diameter / 24
        width = max(2, round(3.25 * unit))
        for start, end in [((7.5, 7.5), (16.5, 16.5)), ((16.5, 7.5), (7.5, 16.5))]:
            a = (pad + start[0] * unit, pad + start[1] * unit)
            b = (pad + end[0] * unit, pad + end[1] * unit)
            pygame.draw.line(image, theme.WHITE, a, b, width)
            for point in (a, b):
                pygame.draw.circle(image, theme.WHITE, point, width / 2)
    return image


def dashed_ring(surface: pygame.Surface, color, center, radius: float, width: float) -> None:
    """A circle drawn as dashes, like a dashed border on a round box."""
    count = max(8, round(2 * math.pi * radius / (width * 3.4)))
    step = 2 * math.pi / count
    length = step * 0.6
    inner, outer = radius - width, radius
    for index in range(count):
        angles = [index * step + length * k / 4 for k in range(5)]
        points = [(center[0] + outer * math.cos(a), center[1] + outer * math.sin(a)) for a in angles]
        points += [(center[0] + inner * math.cos(a), center[1] + inner * math.sin(a)) for a in reversed(angles)]
        pygame.draw.polygon(surface, color, points)


def distance(a: Cell, b: Cell) -> int:
    return abs(a.col - b.col) + abs(a.row - b.row)


def farthest_from(cell: Cell, cells: list[Cell]) -> Cell:
    far = cells[0]
    for each in cells[1:]:
        if distance(each, cell) > distance(far, cell):
            far = each
    return far


@dataclass
class Press:
    """The mouse button, while it is down on the board."""

    cell: Cell
    pos: tuple[int, int]
    #: Whether it went down on a peg, which it can then drag.
    on_peg: bool
    is_dragging: bool = False


@dataclass(frozen=True)
class Drag:
    start: Cell
    dx: int
    dy: int
    #: The cell under the mouse.
    over: Cell | None


@dataclass(frozen=True)
class Change:
    """What changed from one board to the next, so it can be animated."""

    #: A peg that moved, from and to: forward by a jump, or back by undo.
    moved: tuple[Cell, Cell] | None
    #: The peg a jump took off.
    taken: Cell | None
    #: Pegs that came back by undo or restart, other than one that moved.
    returned: tuple[Cell, ...]
    #: Whether the peg that moved was dragged there, so it drops instead of hopping.
    dropped: bool


def change_between(rules: ModuleType, before: Board, after: Board, dropped: tuple[Cell, Cell] | None) -> Change:
    added = [cell for cell in play.GRID if not rules.peg_at(before, cell) and rules.peg_at(after, cell)]
    removed = [cell for cell in play.GRID if rules.peg_at(before, cell) and not rules.peg_at(after, cell)]
    if len(added) == 1 and 1 <= len(removed) <= 2:
        # A jump: the peg that moved is the one farther away.
        to = added[0]
        start = farthest_from(to, removed)
        taken = next((cell for cell in removed if cell != start), None)
        return Change((start, to), taken, (), dropped == (start, to))
    if len(removed) == 1 and len(added) == 2:
        # An undo: the peg flies back, and the one it took reappears.
        start = removed[0]
        to = farthest_from(start, added)
        return Change((start, to), None, tuple(cell for cell in added if cell != to), False)
    return Change(None, None, tuple(added), False)


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state = play.start_game(rules, load_best())
        #: The cell the mouse is over, or the keyboard cursor when keyboard is True.
        self.pointer: Cell | None = None
        self.keyboard = False
        self.press: Press | None = None
        self.drag: Drag | None = None
        #: The last jump made by dragging, until its landing is animated.
        self.dropped: tuple[Cell, Cell] | None = None
        #: The board the animations started from, and what changed since.
        self.shown = play.current_board(self.state)
        self.change: Change | None = None
        self.change_age = 0.0
        #: How big each peg is drawn: picked ones grow a little.
        self.scales: dict[Cell, float] = {}
        self.clock = 0.0
        self.over_for = 0.0
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.undo_button = ui.Button("Undo", self.undo)
        self.restart_button = ui.Button("Restart", self.restart)
        self.result_button = ui.Button("Play again", self.restart, primary=True)

    # Actions

    def set_state(self, state) -> None:
        before = self.state.best
        self.state = state
        if state.best != before:
            save_best(state.best)

    def pick(self, cell: Cell) -> None:
        self.set_state(play.pick(self.rules, self.state, cell))

    def jump(self, start: Cell, to: Cell) -> None:
        self.set_state(play.try_jump(self.rules, self.state, start, to))

    def let_go(self) -> None:
        self.state = play.let_go(self.state)

    def undo(self) -> None:
        self.state = play.undo(self.rules, self.state)

    def restart(self) -> None:
        self.state = play.restart(self.state)

    # What the game looks like now

    @property
    def board(self) -> Board:
        return play.current_board(self.state)

    @property
    def jumps(self) -> int:
        return len(self.state.history) - 1

    def is_over(self) -> bool:
        return not self.rules.any_jump_left(self.board)

    def result_shown(self) -> bool:
        return self.is_over() and self.over_for > 0.5

    def has_peg(self, cell: Cell) -> bool:
        return play.is_in_grid(cell) and bool(self.rules.peg_at(self.board, cell))

    def active(self) -> Cell | None:
        """The picked peg, while the game goes on."""
        return None if self.is_over() else self.state.picked

    def cursor(self) -> Cell | None:
        return self.pointer if self.keyboard else None

    def aim(self) -> Cell | None:
        """The hole pointed at, by the mouse, a drag or the keyboard."""
        if self.is_over():
            return None
        return self.drag.over if self.drag else self.pointer

    def targets(self, active: Cell | None) -> list[Cell]:
        return list(self.rules.jumps_from(self.board, active)) if active else []

    def taken(self, active: Cell | None, aim: Cell | None) -> Cell | None:
        """The peg a jump from active to aim would take."""
        if not active or not aim or not self.rules.can_jump(self.board, active, aim):
            return None
        middle = self.rules.middle_of(active, aim)
        try:
            col, row = middle
        except (TypeError, ValueError):
            return None
        # Only a whole cell right in the middle, as on the web, where halfway
        # between cells three apart is no cell at all.
        is_cell = all(isinstance(value, int) and not isinstance(value, bool) for value in (col, row))
        is_halfway = (active.col + aim.col) % 2 == 0 and (active.row + aim.row) % 2 == 0
        if is_cell and is_halfway and self.has_peg(Cell(col, row)):
            return Cell(col, row)
        return None

    def cell_at(self, pos: tuple[int, int]) -> Cell | None:
        rect = self.board_rect
        if rect.width == 0:
            return None
        cell = Cell(math.floor((pos[0] - rect.x) * SIZE / rect.width), math.floor((pos[1] - rect.y) * SIZE / rect.height))
        return cell if play.is_in_grid(cell) else None

    # Input

    def handle_event(self, event: pygame.event.Event) -> None:
        buttons = [self.undo_button, self.restart_button]
        if self.result_shown():
            buttons.append(self.result_button)
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.MOUSEMOTION:
            self.mouse_moved(event.pos)
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            self.mouse_down(event.pos)
        elif event.type == pygame.MOUSEBUTTONUP and event.button == 1:
            self.mouse_up(event.pos)
        elif event.type == pygame.WINDOWLEAVE and not self.keyboard:
            self.pointer = None
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def mouse_moved(self, pos: tuple[int, int]) -> None:
        cell = self.cell_at(pos)
        if cell is not None:
            self.pointer, self.keyboard = cell, False
        elif not self.keyboard:
            self.pointer = None
        press = self.press
        if press is None or not press.on_peg:
            return
        dx, dy = pos[0] - press.pos[0], pos[1] - press.pos[1]
        if not press.is_dragging and math.hypot(dx, dy) < DRAG_START:
            return
        if not press.is_dragging:
            press.is_dragging = True
            self.pick(press.cell)
        self.drag = Drag(press.cell, dx, dy, cell)

    def mouse_down(self, pos: tuple[int, int]) -> None:
        cell = self.cell_at(pos)
        if cell is None:
            return
        self.press = Press(cell, pos, not self.is_over() and self.has_peg(cell))
        self.pointer, self.keyboard = cell, False

    def mouse_up(self, pos: tuple[int, int]) -> None:
        press, self.press = self.press, None
        if press is None:
            return
        cell = self.cell_at(pos)
        if press.is_dragging:
            self.drag = None
            if cell is not None and cell != press.cell:
                self.dropped = (press.cell, cell)
                self.jump(press.cell, cell)
            return
        if cell == press.cell:
            self.pick(cell)

    def handle_key(self, event: pygame.event.Event) -> None:
        cursor = self.cursor()
        active = self.active()
        if event.key in ARROWS:
            dc, dr = ARROWS[event.key]
            start = cursor or active or CENTER

            def step(cell: Cell) -> Cell:
                return Cell(cell.col + dc, cell.row + dr)

            to = step(start) if cursor else start
            # Skip the corners, which have no holes.
            while play.is_in_grid(to) and not self.rules.is_on_board(to):
                to = step(to)
            self.pointer, self.keyboard = (to if play.is_in_grid(to) else start), True
        elif event.key in (pygame.K_RETURN, pygame.K_KP_ENTER, pygame.K_SPACE):
            if cursor:
                self.pick(cursor)
            else:
                self.pointer, self.keyboard = active or CENTER, True
        elif event.key == pygame.K_ESCAPE:
            self.let_go()
        elif event.key == pygame.K_z and event.mod & (pygame.KMOD_CTRL | pygame.KMOD_META):
            self.undo()

    # Animation

    def update(self, seconds: float) -> None:
        self.clock += seconds
        board = self.board
        if board is not self.shown:
            self.change = change_between(self.rules, self.shown, board, self.dropped)
            self.dropped = None
            self.change_age = 0.0
            self.shown = board
        else:
            self.change_age += seconds
        active = self.active()
        scales = {}
        for cell in play.GRID:
            if self.has_peg(cell):
                target = PICKED if cell == active else 1.0
                scales[cell] = theme.approach(self.scales.get(cell, target), target, seconds * (PICKED - 1) / GROW)
        self.scales = scales
        self.over_for = self.over_for + seconds if self.is_over() else 0.0

    def motion(self, cell: Cell) -> tuple[float, float, float, float]:
        """How the peg at cell is drawn right now: its offset from its hole in
        squares, its scale and its opacity."""
        scale = self.scales.get(cell, 1.0)
        change, age = self.change, self.change_age
        if change and change.moved and change.moved[1] == cell:
            start = change.moved[0]
            if change.dropped and age < DROP:
                return 0.0, 0.0, DRAGGED + (scale - DRAGGED) * theme.ease_out(age / DROP), 1.0
            if not change.dropped and age < HOP:
                t = age / HOP
                along = 1 - ease_in_out(t)
                bump = math.sin(math.pi * t)
                return (start.col - cell.col) * along, (start.row - cell.row) * along, scale + (1.3 - scale) * bump, 1.0
        if change and cell in change.returned and age < BACK:
            t = theme.ease_out(age / BACK)
            return 0.0, 0.0, scale * (0.4 + 0.6 * t), t
        return 0.0, 0.0, scale, 1.0

    def is_moving(self, cell: Cell) -> bool:
        change = self.change
        if not change or not change.moved or change.moved[1] != cell:
            return False
        return self.change_age < (DROP if change.dropped else HOP)

    # Words

    def readout(self, active: Cell | None, aim: Cell | None, taken: Cell | None, targets: list[Cell]) -> str:
        cursor = self.cursor()
        if self.is_over():
            return "No jumps left."
        if active and aim and taken:
            return f"Jump to {name(aim)}, taking the peg in {name(taken)}."
        if active:
            how = "Move to a lit hole and press Enter." if cursor else "Click a lit hole, or drag the peg there."
            if not targets:
                return f"Picked {name(active)}. No hole lights up for it."
            return f"Picked {name(active)}. {how}"
        if cursor:
            where = name(cursor).capitalize()
            if self.has_peg(cursor):
                return f"{where}: a peg. Press Enter to pick it."
            return f"{where}: an empty hole."
        return "Jump a peg over a neighbor to take it off. Leave as few pegs as you can."

    # Drawing

    def square(self, cell: Cell) -> pygame.Rect:
        size = self.board_rect.width // SIZE
        return pygame.Rect(self.board_rect.x + cell.col * size, self.board_rect.y + cell.row * size, size, size)

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        board = self.board
        best = self.state.best
        pegs = self.rules.pegs_left(board)
        stats = [("Pegs", str(pegs)), ("Jumps", str(self.jumps)), ("Best", "–" if best is None else str(best))]
        # The board is square, and gets the room the header and the controls leave.
        side = max(140, min(560, rect.width - 20, rect.height - 214))
        side -= side % SIZE
        column = pygame.Rect(0, 0, side + 20, rect.height)
        column.midtop = rect.midtop
        top = ui.header(surface, column, "Peg Solitaire", stats) + 14
        self.board_rect = pygame.Rect(column.x + 10, top + 10, side, side)
        ui.board_frame(surface, self.board_rect)
        frame = self.board_rect.inflate(20, 20)

        active = self.active()
        aim = self.aim()
        targets = self.targets(active)
        taken = self.taken(active, aim)
        self.draw_board(surface, active, aim, taken, targets)

        ui.text(surface, self.readout(active, aim, taken, targets), 16, theme.MUTED, (frame.x, frame.bottom + 12), wrap=frame.width)
        self.undo_button.enabled = self.restart_button.enabled = self.jumps > 0
        ui.layout_row([self.undo_button, self.restart_button], frame.right, frame.bottom + 72, align="right")
        self.undo_button.draw(surface)
        self.restart_button.draw(surface)

        if self.result_shown():
            in_center = bool(self.rules.peg_at(board, CENTER))
            summary = "No jumps left."
            if pegs == 1:
                summary = "The last peg is right in the center." if in_center else "One peg left. Next time, in the center?"
            badge = "New best" if self.state.is_record else None
            unit = "peg left" if pegs == 1 else "pegs left"
            title = str(self.rules.rating_for(pegs, in_center))
            ui.result_panel(surface, self.board_rect, title, [summary], str(pegs), badge, self.result_button, unit=unit)

    def draw_board(self, surface, active: Cell | None, aim: Cell | None, taken: Cell | None, targets: list[Cell]) -> None:
        size = self.board_rect.width // SIZE
        holes = {cell for cell in play.GRID if self.rules.is_on_board(cell)}

        # The plate the holes are drilled in: its squares join up into a cross,
        # with round corners on the outside.
        for cell in holes:
            def is_open(dc: int, dr: int) -> bool:
                return Cell(cell.col + dc, cell.row) not in holes and Cell(cell.col, cell.row + dr) not in holes

            radius = round(size * 0.28)
            corners = [radius if is_open(dc, dr) else 0 for dc, dr in [(-1, -1), (1, -1), (1, 1), (-1, 1)]]
            pygame.draw.rect(surface, PLATE, self.square(cell), border_top_left_radius=corners[0], border_top_right_radius=corners[1],
                             border_bottom_right_radius=corners[2], border_bottom_left_radius=corners[3])

        pulse = (self.clock / PULSE) % 2
        grow = 1 + 0.12 * ease_in_out(pulse if pulse <= 1 else 2 - pulse)
        for cell in holes:
            center = self.square(cell).center
            pygame.draw.aacircle(surface, theme.mix(PLATE, theme.WHITE, 0.09), (center[0], center[1] + 1), size * HOLE_RADIUS)
            pygame.draw.aacircle(surface, HOLE, center, size * HOLE_RADIUS)
            if cell == CENTER:
                # The best place for the last peg.
                pygame.draw.aacircle(surface, theme.mix(PLATE, theme.YELLOW, 0.6), center, size * CENTER_RING, 2)
            if cell in targets:
                if cell == aim:
                    pygame.draw.aacircle(surface, theme.WHITE, center, size * TARGET_RING, 3)
                    pygame.draw.aacircle(surface, theme.WHITE, center, size * TARGET_DOT)
                else:
                    dashed_ring(surface, theme.GREEN, center, size * TARGET_RING * grow, 3)
                    pygame.draw.aacircle(surface, theme.GREEN, center, size * TARGET_DOT * grow)

        # The pegs: the ones that stay put first, then the ones on top.
        dragged = self.drag.start if self.drag else None
        on_top = []
        for cell in play.GRID:
            if not self.has_peg(cell) or cell == dragged:
                continue
            if cell == active or self.is_moving(cell):
                on_top.append(cell)
                continue
            self.draw_peg(surface, cell, size, False, cell == taken)
        change = self.change
        if change and change.taken and GONE_DELAY + GONE > self.change_age:
            # The peg a jump took, fading out where it was.
            t = ease_in((self.change_age - GONE_DELAY) / GONE)
            center = self.square(change.taken).center
            self.blit_peg(surface, center, size, 1 - 0.7 * t, 1 - t, False, False, False)
        for cell in sorted(on_top, key=self.is_moving):
            self.draw_peg(surface, cell, size, cell == active, cell == taken)

        cursor = self.cursor()
        if cursor:
            box = self.square(cursor).inflate(-4, -4)
            pygame.draw.rect(surface, theme.WHITE, box.inflate(6, 6), width=3, border_radius=round(box.width * 0.24) + 3)

        if self.drag and self.has_peg(self.drag.start):
            center = self.square(self.drag.start).center
            self.blit_peg(surface, (center[0] + self.drag.dx, center[1] + self.drag.dy), size, DRAGGED, 1.0, True, False, True)

    def draw_peg(self, surface, cell: Cell, size: int, picked: bool, taken: bool) -> None:
        dx, dy, scale, opacity = self.motion(cell)
        center = self.square(cell).center
        at = (center[0] + dx * size, center[1] + dy * size)
        self.blit_peg(surface, at, size, scale, opacity, picked, taken, picked)

    @staticmethod
    def blit_peg(surface, center, size: int, scale: float, opacity: float, ring: bool, cross: bool, lifted: bool) -> None:
        if opacity <= 0 or scale <= 0:
            return
        image = peg_image(round(size * PEG_RADIUS * 2 * scale), ring, cross, lifted)
        image.set_alpha(round(255 * opacity * (0.6 if cross else 1)))
        surface.blit(image, image.get_rect(center=(round(center[0]), round(center[1]))))
