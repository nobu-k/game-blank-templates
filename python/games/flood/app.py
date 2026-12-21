"""Flood on the screen: the board, the numbers, the color buttons and the wave
of color that spreads from the top-left corner."""

from __future__ import annotations

import math
from dataclasses import dataclass, field
from types import ModuleType

import pygame

from games.flood import state as play
from games.flood.look import capital_name, color_name, fill_of, shape_of
from games.flood.model import COLORS, CORNER, DEFAULT_SIZE, MOVE_LIMITS, SIZE_NAMES, SIZES, Board, Cell
from games.shared import storage, theme, ui
from games.shared.app import GameApp
from games.shared.theme import ease_out, mix

ARROWS = {pygame.K_LEFT: (-1, 0), pygame.K_RIGHT: (1, 0), pygame.K_UP: (0, -1), pygame.K_DOWN: (0, 1)}
DIGITS = {getattr(pygame, f"K_{number}"): number - 1 for number in range(1, COLORS + 1)}
DIGITS.update({getattr(pygame, f"K_KP{number}"): number - 1 for number in range(1, COLORS + 1)})
BEST_KEY = "flood.best"

#: How long a square takes to change color or join the region, and how much
#: later each diagonal starts than the one before: a wave from the corner.
FADE_SECONDS = 0.24
WAVE_SECONDS = 0.009
#: A square outside the region takes this much of its place; one inside, all of it.
TILE = 0.88
#: The rect a mark is drawn in, as a share of its square.
MARK = 0.52
#: How strongly the marks of the region's squares show.
REGION_MARK = 0.3
#: The dark line under the region's white outline, and under the cursor's.
SHADE = (13, 22, 29)
PALETTE_HEIGHT = 48
SWATCH = 28
#: The hinted color's button hops this many times, this long each.
HOPS = 3
HOP_SECONDS = 0.7


def count(amount: int, noun: str) -> str:
    return f"{amount} {noun}{'' if amount == 1 else 's'}"


def load_best() -> dict[int, int]:
    """The best results saved earlier, leaving out anything that isn't one."""
    stored = storage.load(BEST_KEY, {})
    best = {}
    if isinstance(stored, dict):
        for size in SIZES:
            moves = stored.get(str(size))
            if isinstance(moves, int) and not isinstance(moves, bool) and moves > 0:
                best[size] = moves
    return best


def save_best(best: dict[int, int]) -> None:
    storage.save(BEST_KEY, {str(size): moves for size, moves in best.items()})


class Square:
    """How one square looks, on its way from its last look to its new one: a new
    color, or joining the region, fades in over FADE_SECONDS after a delay."""

    def __init__(self, color, in_region: bool) -> None:
        self.color = color
        self.in_region = in_region
        fill, ink = fill_of(color)
        self.start = (fill, ink, 1.0 if in_region else 0.0)
        self.age = FADE_SECONDS

    def now(self) -> tuple[tuple, tuple, float]:
        """The fill, the mark's ink, and how far it has joined the region (0 to 1)."""
        t = ease_out(self.age / FADE_SECONDS)
        fill, ink = fill_of(self.color)
        joined = 1.0 if self.in_region else 0.0
        start_fill, start_ink, start_joined = self.start
        return mix(start_fill, fill, t), mix(start_ink, ink, t), start_joined + (joined - start_joined) * t

    def change(self, color, in_region: bool, delay: float) -> None:
        if color == self.color and in_region == self.in_region:
            return
        self.start = self.now()
        self.color = color
        self.in_region = in_region
        self.age = -delay


@dataclass
class View:
    """What the rules say about one board. Worked out once per board, not every frame."""

    #: color_at for every square, row by row.
    colors: list[list[int]]
    #: The region's cells, each once and all on the board, whatever region returns.
    region: list[Cell]
    current: int
    is_won: bool
    #: region_size_after for each color, once it was asked for.
    after: dict[int, int] = field(default_factory=dict)


@dataclass(frozen=True)
class Pointer:
    """What the player points at: a square (with the mouse or the keyboard), or a color button."""

    cell: Cell | None = None
    keyboard: bool = False
    color: int | None = None


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state = play.start_game(DEFAULT_SIZE, play.create_board(rules, DEFAULT_SIZE), load_best())
        self.pointer: Pointer | None = None
        self.squares: list[list[Square]] = []
        self.view_key = None
        self.view_cache: View | None = None
        self.shown_hint: int | None = None
        self.hint_for = 0.0
        self.over_for = 0.0
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.palette_rects: list[pygame.Rect] = []
        self.size_buttons = [ui.Choice(SIZE_NAMES[size], lambda size=size: self.new_game(size)) for size in SIZES]
        self.hint_button = ui.Button("Hint", self.hint)
        self.restart_button = ui.Button("Restart", self.restart)
        self.new_button = ui.Button("New game", self.new_game)
        self.try_again_button = ui.Button("Try again", self.restart)
        self.result_new_button = ui.Button("New game", self.new_game)

    # Actions

    def new_game(self, size: int | None = None) -> None:
        self.state = play.new_game(self.rules, self.state, size or self.state.size)

    def restart(self) -> None:
        self.state = play.restart(self.state)

    def hint(self) -> None:
        self.state = play.show_hint(self.rules, self.state)

    def remember_best(self, before: dict[int, int]) -> None:
        if self.state.best != before:
            save_best(self.state.best)

    def pick(self, color: int) -> None:
        before = self.state.best
        self.state = play.pick(self.rules, self.state, color)
        self.remember_best(before)

    def pick_at(self, cell: Cell) -> None:
        before = self.state.best
        self.state = play.pick_at(self.rules, self.state, cell)
        self.remember_best(before)

    # What the rules say about the board

    @property
    def board(self) -> Board:
        return self.state.board

    @property
    def lines(self) -> int:
        """How many rows, and columns, the board has."""
        return max(1, len(self.board))

    def view(self) -> View:
        """The colors, the region and the win, for the board as it is now."""
        key = tuple(tuple(squares) for squares in self.board)
        if key != self.view_key or self.view_cache is None:
            board = self.board
            colors = [[self.rules.color_at(board, Cell(col, row)) for col in range(len(squares))] for row, squares in enumerate(board)]
            self.view_cache = View(colors, self.region_of(board), self.rules.color_at(board, CORNER), bool(self.rules.is_one_color(board)))
            self.view_key = key
        return self.view_cache

    def region_of(self, board: Board) -> list[Cell]:
        seen: set[Cell] = set()
        cells = []
        for each in self.rules.region(board):
            if not isinstance(each, (tuple, list)) or len(each) != 2:
                continue
            cell = Cell(*each)
            if play.is_on_board(board, cell) and cell not in seen:
                seen.add(cell)
                cells.append(cell)
        return cells

    def size_after(self, color: int) -> int:
        view = self.view()
        if color not in view.after:
            view.after[color] = self.rules.region_size_after(self.board, color)
        return view.after[color]

    def limit(self) -> int:
        return MOVE_LIMITS[self.state.size]

    def left(self) -> int:
        return self.rules.moves_left(self.state.moves, self.limit())

    def is_lost(self) -> bool:
        return not self.view().is_won and self.left() <= 0

    def is_over(self) -> bool:
        return self.view().is_won or self.is_lost()

    def result_shows(self) -> bool:
        return self.is_over() and self.over_for > 0.5

    # What the player points at

    def clamp(self, cell: Cell) -> Cell:
        last = self.lines - 1
        return Cell(max(0, min(cell.col, last)), max(0, min(cell.row, last)))

    def pointed_cell(self) -> Cell | None:
        """The square pointed at. A new game can be smaller, so it stays on the board."""
        if self.pointer is None or self.pointer.cell is None:
            return None
        return self.clamp(self.pointer.cell)

    def cursor(self) -> Cell | None:
        """Where the keyboard's cursor is, if it's on the board."""
        return self.pointed_cell() if self.pointer and self.pointer.keyboard else None

    def pointed(self) -> int | None:
        """The color pointed at, on the board or among the buttons."""
        if self.is_over() or self.pointer is None:
            return None
        cell = self.pointed_cell()
        if cell is not None:
            return self.view().colors[cell.row][cell.col]
        return self.pointer.color

    def cell_at(self, pos: tuple[int, int]) -> Cell | None:
        rect = self.board_rect
        if not rect.collidepoint(pos):
            return None
        size = rect.width / self.lines
        return self.clamp(Cell(int((pos[0] - rect.x) / size), int((pos[1] - rect.y) / size)))

    def cell_center(self, cell: Cell) -> tuple[int, int]:
        size = self.board_rect.width / self.lines
        return (round(self.board_rect.x + (cell.col + 0.5) * size), round(self.board_rect.y + (cell.row + 0.5) * size))

    def palette_at(self, pos: tuple[int, int]) -> int | None:
        for color, rect in enumerate(self.palette_rects):
            if rect.collidepoint(pos):
                return color
        return None

    # Input

    def handle_event(self, event: pygame.event.Event) -> None:
        buttons = [*self.size_buttons, self.hint_button, self.restart_button, self.new_button]
        if self.result_shows():
            buttons += [self.result_new_button] if self.view().is_won else [self.try_again_button, self.result_new_button]
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.MOUSEMOTION:
            self.point_at(event.pos)
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            color = self.palette_at(event.pos)
            cell = self.cell_at(event.pos)
            if color is not None:
                self.pick(color)
            elif cell is not None:
                self.pick_at(cell)
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def point_at(self, pos: tuple[int, int]) -> None:
        cell = self.cell_at(pos)
        color = self.palette_at(pos)
        if cell is not None:
            self.pointer = Pointer(cell=cell)
        elif color is not None:
            self.pointer = Pointer(color=color)
        elif self.pointer and not self.pointer.keyboard:
            self.pointer = None

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.mod & (pygame.KMOD_CTRL | pygame.KMOD_ALT | pygame.KMOD_META):
            return
        if event.key in DIGITS:
            self.pick(DIGITS[event.key])
        elif event.key in ARROWS:
            dx, dy = ARROWS[event.key]
            cursor = self.cursor()
            self.pointer = Pointer(cell=self.clamp(Cell(cursor.col + dx, cursor.row + dy)) if cursor else CORNER, keyboard=True)
        elif event.key in (pygame.K_RETURN, pygame.K_KP_ENTER, pygame.K_SPACE):
            cursor = self.cursor()
            if cursor:
                self.pick_at(cursor)
            else:
                self.pointer = Pointer(cell=CORNER, keyboard=True)
        elif event.key == pygame.K_h and not self.is_over():
            self.hint()
        elif event.key == pygame.K_r and self.state.moves > 0:
            self.restart()
        elif event.key == pygame.K_n:
            self.new_game()

    # Animation

    def update(self, seconds: float) -> None:
        view = self.view()
        inside = set(view.region)
        size = len(view.colors)
        if len(self.squares) != size or any(len(row) != len(colors) for row, colors in zip(self.squares, view.colors)):
            self.squares = [[Square(color, Cell(col, row) in inside) for col, color in enumerate(colors)] for row, colors in enumerate(view.colors)]
        for row, colors in enumerate(view.colors):
            for col, color in enumerate(colors):
                square = self.squares[row][col]
                square.change(color, Cell(col, row) in inside, (col + row) * WAVE_SECONDS)
                square.age += seconds
        hint = None if self.is_over() else self.state.hint
        if hint != self.shown_hint:
            self.shown_hint = hint
            self.hint_for = 0.0
        self.hint_for += seconds
        self.over_for = self.over_for + seconds if self.is_over() else 0.0

    # Words

    def readout(self) -> str:
        view = self.view()
        total = self.lines * self.lines
        region_text = f"Your region has {len(view.region)} of {total} squares."
        pointed, current, last = self.pointed(), view.current, self.state.last
        if view.is_won:
            return f"The whole board is {color_name(current)}, after {count(self.state.moves, 'move')}."
        if self.is_lost():
            return f"No moves left. {region_text}"
        if pointed is not None and pointed == current and (last is None or last.color != current):
            return f"{capital_name(pointed)} is your color already. Pick another one."
        if pointed is not None and pointed != current:
            after = self.size_after(pointed)
            if after > len(view.region):
                return f"{capital_name(pointed)}: your region would grow to {after} of {total} squares (+{after - len(view.region)})."
            return f"{capital_name(pointed)}: no squares would join your region."
        if self.state.hint is not None:
            return f"Hint: {color_name(self.state.hint)} grows your region the most, to {self.size_after(self.state.hint)} squares."
        if last:
            joined = f"{count(last.gained, 'square')} joined." if last.gained > 0 else "no squares joined."
            return f"{capital_name(last.color)}: {joined} {region_text}"
        return f"Fill the board with one color in {self.limit()} moves. {region_text}"

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        view = self.view()
        over = self.is_over()
        best = self.state.best.get(self.state.size)
        stats = [("Moves", str(self.state.moves)), ("Left", str(self.left())), ("Best", str(best) if best else "–")]
        # The board is square, and gets the room the header and the controls leave.
        side = max(160, min(560, rect.width - 20, rect.height - 318))
        column = pygame.Rect(0, 0, side + 20, rect.height)
        column.midtop = rect.midtop
        top = ui.header(surface, column, "Flood", stats) + 14
        self.board_rect = pygame.Rect(column.x + 10, top + 10, side, side)
        frame = ui.board_frame(surface, self.board_rect).inflate(20, 20)
        self.draw_board(surface, view, None if over else self.cursor())

        ui.text(surface, self.readout(), 16, theme.MUTED, (frame.x, frame.bottom + 12), wrap=frame.width)
        palette_y = frame.bottom + 64
        hint = None if over else self.state.hint
        pointed = self.pointed() if self.pointed_cell() is not None else None
        self.draw_palette(surface, frame, palette_y, view.current, hint, pointed, over)

        sizes_y = palette_y + PALETTE_HEIGHT + 14
        ui.choice_row(surface, "Size", self.size_buttons, frame.x, sizes_y, selected=SIZES.index(self.state.size))
        self.hint_button.enabled = not over
        self.restart_button.enabled = self.state.moves > 0
        actions = [self.hint_button, self.restart_button, self.new_button]
        ui.layout_row(actions, frame.x, sizes_y + 52)
        for button in actions:
            button.draw(surface)

        if self.result_shows():
            self.draw_result(surface, view)

    def square_rect(self, col: int, row: int) -> pygame.Rect:
        size = self.board_rect.width / self.lines
        x, y = self.board_rect.x, self.board_rect.y
        left, top = round(x + col * size), round(y + row * size)
        return pygame.Rect(left, top, round(x + (col + 1) * size) - left, round(y + (row + 1) * size) - top)

    def draw_board(self, surface: pygame.Surface, view: View, cursor: Cell | None) -> None:
        size = self.board_rect.width / self.lines
        for row, squares in enumerate(self.squares):
            for col, square in enumerate(squares):
                place = self.square_rect(col, row)
                fill, ink, joined = square.now()
                scale = TILE + (1 - TILE) * joined
                tile = place.inflate(-round(place.width * (1 - scale)), -round(place.height * (1 - scale)))
                radius = round(0.16 * size * (1 - joined))
                pygame.draw.rect(surface, fill, tile, border_radius=radius)
                shape = shape_of(square.color)
                if shape:
                    mark = pygame.Rect(0, 0, round(size * MARK), round(size * MARK))
                    mark.center = place.center
                    ui.symbol(surface, shape, mix(fill, ink, 1 - (1 - REGION_MARK) * joined), mark)
        self.draw_outline(surface, view.region)
        if cursor:
            place = self.square_rect(*cursor)
            box = place.inflate(-round(place.width * 0.12), -round(place.height * 0.12))
            pygame.draw.rect(surface, SHADE, box.inflate(2, 2), width=5)
            ui.dashed_rect(surface, theme.WHITE, box, 0, 2, 4, 3)

    def draw_outline(self, surface: pygame.Surface, region: list[Cell]) -> None:
        """Where the region ends: a white line on a dark edge."""
        inside = set(region)
        edges = []
        for col, row in region:
            place = self.square_rect(col, row)
            if (col, row - 1) not in inside:
                edges.append(((place.left, place.top), (place.right, place.top)))
            if (col, row + 1) not in inside:
                edges.append(((place.left, place.bottom), (place.right, place.bottom)))
            if (col - 1, row) not in inside:
                edges.append(((place.left, place.top), (place.left, place.bottom)))
            if (col + 1, row) not in inside:
                edges.append(((place.right, place.top), (place.right, place.bottom)))
        frame = self.board_rect.inflate(16, 16)
        shade = pygame.Surface(frame.size, pygame.SRCALPHA)
        for width, color, target in [(6, (*SHADE, 204), shade), (3, theme.WHITE, None)]:
            for (x0, y0), (x1, y1) in edges:
                line = pygame.Rect(min(x0, x1) - width // 2, min(y0, y1) - width // 2, abs(x1 - x0) + width, abs(y1 - y0) + width)
                if target is None:
                    pygame.draw.rect(surface, color, line)
                else:
                    pygame.draw.rect(target, color, line.move(-frame.x, -frame.y))
            if target is not None:
                surface.blit(target, frame)

    def draw_palette(self, surface: pygame.Surface, frame: pygame.Rect, y: int, current, hint, pointed, over: bool) -> None:
        """A button for every color. Keys 1 to 6 do the same."""
        gap = 6
        width = min(72, (frame.width - gap * (COLORS - 1)) // COLORS)
        left = frame.centerx - (width * COLORS + gap * (COLORS - 1)) // 2
        mouse = pygame.mouse.get_pos()
        self.palette_rects = []
        for color in range(COLORS):
            rect = pygame.Rect(left + color * (width + gap), y, width, PALETTE_HEIGHT)
            self.palette_rects.append(rect)
            # Drawn on its own, so that a disabled button can fade as a whole.
            button = pygame.Surface((rect.width + 8, rect.height + 8), pygame.SRCALPHA)
            inner = pygame.Rect(4, 4, rect.width, rect.height)
            if color == hint:
                inner.y -= round(3 * math.sin(math.pi * (self.hint_for % HOP_SECONDS) / HOP_SECONDS) ** 2) if self.hint_for < HOPS * HOP_SECONDS else 0
            is_current = color == current
            edge = theme.ACCENT if not over and (color in (hint, pointed) or rect.collidepoint(mouse)) else theme.CONTROL_EDGE
            if is_current:
                pygame.draw.rect(button, theme.PAGE, inner, border_radius=10)
                ui.dashed_rect(button, edge, inner, 10, 1, 3, 3)
            else:
                pygame.draw.rect(button, theme.CONTROL, inner, border_radius=10)
                pygame.draw.rect(button, edge, inner, width=1, border_radius=10)
            if color == hint:
                pygame.draw.rect(button, theme.ACCENT, inner.inflate(4, 4), width=3, border_radius=12)
            fill, ink = fill_of(color)
            background = theme.PAGE if is_current else theme.CONTROL
            fade = 0.35 if is_current else 1.0
            swatch = pygame.Rect(0, 0, SWATCH, SWATCH)
            swatch.center = inner.center
            swatch_color = mix(background, fill, fade)
            button.blit(ui.smooth(swatch.size, lambda big, scale: pygame.draw.rect(big, swatch_color, big.get_rect(), border_radius=6 * scale), background=background), swatch)
            ui.symbol(button, shape_of(color), mix(background, ink, fade), swatch.inflate(-4, -4))
            ui.text(button, str(color + 1), 11, theme.MUTED, (inner.right - 5, inner.bottom - 3), "bottomright", bold=True)
            if over:
                button.set_alpha(round(255 * 0.45))
            surface.blit(button, (rect.x - 4, rect.y - 4))

    def draw_result(self, surface: pygame.Surface, view: View) -> None:
        if view.is_won:
            moves = self.state.moves
            badge = "New best" if self.state.is_record else None
            unit = "move" if moves == 1 else "moves"
            line = f"The whole board is {color_name(view.current)}."
            ui.result_panel(surface, self.board_rect, "Flooded!", [line], str(moves), badge, unit=unit, buttons=[self.result_new_button], primary=0)
        else:
            still = self.lines * self.lines - len(view.region)
            buttons = [self.try_again_button, self.result_new_button]
            ui.result_panel(surface, self.board_rect, "Out of moves", [f"{count(still, 'square')} still to flood."], None, None, buttons=buttons, primary=1)
