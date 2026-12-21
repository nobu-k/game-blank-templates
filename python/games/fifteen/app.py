"""The 15 Puzzle on the screen: the tiles, the numbers, the buttons and the sliding."""

from __future__ import annotations

from types import ModuleType
from typing import NamedTuple

import pygame

from games.fifteen import state as play
from games.fifteen.model import SIZES, Cell, Direction, Tiles
from games.shared import storage, theme, ui
from games.shared.theme import ease_out_cubic
from games.shared.app import GameApp

#: Each tile has the color of the row it belongs in, so you can see where it goes.
ROW_COLORS = [theme.RED, theme.YELLOW, theme.BLUE, theme.GREEN]
ARROWS = {
    pygame.K_LEFT: Direction(row=0, col=-1),
    pygame.K_RIGHT: Direction(row=0, col=1),
    pygame.K_UP: Direction(row=-1, col=0),
    pygame.K_DOWN: Direction(row=1, col=0),
}
BEST_KEY = "fifteen.best"
DEFAULT_SIZE = 4
#: How long a tile takes to slide to its new place.
SLIDE_SECONDS = 0.13
#: The board is never wider than this, as on the web page.
MAX_BOARD = 512


def count(amount: int, noun: str) -> str:
    return f"{amount} {noun}{'' if amount == 1 else 's'}"


def index_of(tiles: Tiles, number: int) -> int | None:
    """Where number is in tiles, or None. Unlike tiles.index, never raises."""
    for index, tile in enumerate(tiles):
        if tile == number:
            return index
    return None


def load_best() -> dict[int, int | None]:
    best: dict[int, int | None] = {size: None for size in SIZES}
    stored = storage.load(BEST_KEY, None)
    if isinstance(stored, dict):
        for size in SIZES:
            moves = stored.get(str(size))
            if isinstance(moves, int) and not isinstance(moves, bool) and moves > 0:
                best[size] = moves
    return best


class Move(NamedTuple):
    #: The numbers on the tiles that move, nearest the gap first.
    tiles: list[int]
    #: Which way they go, or None if they jump further than one place.
    way: str | None


def way_between(start: Cell, end: Cell) -> str | None:
    rows = end.row - start.row
    cols = end.col - start.col
    if abs(rows) + abs(cols) != 1:
        return None
    if rows != 0:
        return "up" if rows < 0 else "down"
    return "left" if cols < 0 else "right"


def describe_move(move: Move, done: bool) -> str:
    tiles, way = move
    if len(tiles) == 1:
        names = f"Tile {tiles[0]}"
    else:
        names = f"Tiles {', '.join(str(tile) for tile in tiles[:-1])} and {tiles[-1]}"
    if done:
        verb = "slid" if way else "jumped"
    else:
        verb = ("slide" if way else "jump") + ("s" if len(tiles) == 1 else "")
    return f"{names} {verb} {way}." if way else f"{names} {verb} into the gap."


def brighter(color, amount: float):
    return tuple(min(255, round(channel * amount)) for channel in color)


class Slide:
    """Where a tile is drawn while it slides from start to end, in rows and columns."""

    def __init__(self, start: tuple[float, float], end: tuple[float, float]) -> None:
        self.start = start
        self.end = end
        self.progress = 0.0 if start != end else 1.0

    def at(self) -> tuple[float, float]:
        t = ease_out_cubic(self.progress)
        return (self.start[0] + (self.end[0] - self.start[0]) * t, self.start[1] + (self.end[1] - self.start[1]) * t)


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        #: Seconds since the game opened. The timer counts on this clock.
        self.clock = 0.0
        tiles = play.create_tiles(rules, DEFAULT_SIZE)
        self.state = play.start_game(rules, DEFAULT_SIZE, tiles, load_best())
        #: The place under the mouse. Tiles move away under it, so what it
        #: would do always follows from the current tiles.
        self.hovered: int | None = None
        self.slides: dict[int, Slide] = {}
        self.slides_size = DEFAULT_SIZE
        self.solved_for = 0.0
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.size_buttons = [ui.Button(f"{size} × {size}", lambda size=size: self.choose_size(size)) for size in SIZES]
        self.restart_button = ui.Button("Restart", self.restart)
        self.new_button = ui.Button("New game", self.new_game)
        self.result_button = ui.Button("New game", self.new_game, primary=True)

    # Actions

    def new_game(self, size: int | None = None) -> None:
        size = size or self.state.size
        self.state = play.new_game(self.rules, self.state, size, play.create_tiles(self.rules, size))

    def choose_size(self, size: int) -> None:
        if size != self.state.size:
            self.new_game(size)

    def restart(self) -> None:
        self.state = play.restart(self.rules, self.state)

    def slide(self, index: int) -> None:
        before = self.state.best
        self.state = play.slide(self.rules, self.state, index, self.clock)
        if self.state.best != before:
            storage.save(BEST_KEY, {str(size): moves for size, moves in self.state.best.items()})

    # What is going on

    def is_over(self) -> bool:
        return self.state.solved_at is not None

    def seconds(self) -> int:
        state = self.state
        if state.started_at is None:
            return 0
        end = state.solved_at if state.solved_at is not None else self.clock
        return max(0, int(end - state.started_at))

    def find_move(self, before: Tiles, after: Tiles) -> Move | None:
        """The tiles that are somewhere else in after than in before, nearest the gap first."""
        size = self.state.size
        gap = self.rules.find_gap(before)
        moved = [tile for index, tile in enumerate(before) if tile != 0 and (index >= len(after) or after[index] != tile)]
        moved.sort(key=lambda tile: abs(before.index(tile) - gap))
        if not moved:
            return None
        start = self.rules.cell_of(before.index(moved[0]), size)
        end = index_of(after, moved[0])
        way = None if end is None else way_between(start, self.rules.cell_of(end, size))
        return Move(moved, way)

    def pointed_tile(self) -> int | None:
        """The index of the tile under the mouse, if it's a tile and the game is on."""
        tiles = self.state.tiles
        if self.hovered is None or self.is_over() or self.hovered >= len(tiles):
            return None
        if self.hovered == self.rules.find_gap(tiles):
            return None
        return self.hovered

    def index_at(self, pos: tuple[int, int]) -> int | None:
        rect = self.board_rect
        if not rect.collidepoint(pos):
            return None
        size = self.state.size
        col = min(size - 1, int((pos[0] - rect.x) / rect.width * size))
        row = min(size - 1, int((pos[1] - rect.y) / rect.height * size))
        return row * size + col

    # Input

    def handle_event(self, event: pygame.event.Event) -> None:
        self.restart_button.enabled = self.state.moves > 0
        buttons = [*self.size_buttons, self.restart_button, self.new_button]
        if self.is_over() and self.solved_for > 0.5:
            buttons.append(self.result_button)
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.MOUSEMOTION:
            self.hovered = self.index_at(event.pos)
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            index = self.index_at(event.pos)
            if index is not None:
                self.slide(index)
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.key in ARROWS and not event.mod & (pygame.KMOD_ALT | pygame.KMOD_CTRL | pygame.KMOD_META):
            self.hovered = None
            tiles = self.state.tiles
            index = self.rules.tile_for_arrow(tiles, ARROWS[event.key], self.state.size)
            if isinstance(index, int) and 0 <= index < len(tiles):
                self.slide(index)
        elif event.key == pygame.K_n:
            self.new_game()
        elif event.key == pygame.K_r and self.state.moves > 0:
            self.restart()

    # Animation

    def targets(self) -> dict[int, tuple[float, float]]:
        """Where each tile belongs on the board, in rows and columns. The gap has none."""
        tiles = self.state.tiles
        size = self.state.size
        gap = self.rules.find_gap(tiles)
        places = {}
        for number in range(size * size):
            index = index_of(tiles, number)
            if index is None or index == gap:
                continue
            cell = self.rules.cell_of(index, size)
            places[number] = (float(cell.row), float(cell.col))
        return places

    def animate(self, seconds: float) -> None:
        if self.state.size != self.slides_size:
            # A new size gets new tiles, which don't slide in from old places.
            self.slides = {}
            self.slides_size = self.state.size
        slides = {}
        for number, end in self.targets().items():
            slide = self.slides.get(number)
            if slide is None:
                slide = Slide(end, end)
            elif slide.end != end:
                slide = Slide(slide.at(), end)
            else:
                slide.progress = min(1.0, slide.progress + seconds / SLIDE_SECONDS)
            slides[number] = slide
        self.slides = slides

    def update(self, seconds: float) -> None:
        self.clock += seconds
        self.solved_for = self.solved_for + seconds if self.is_over() else 0.0
        self.restart_button.enabled = self.state.moves > 0
        self.animate(seconds)

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        self.animate(0.0)
        state = self.state
        size = state.size
        tiles = state.tiles

        # Sizes: the board gets whatever room the header and the controls leave.
        top = rect.y + 66 + 14
        side = min(rect.width - 20, rect.bottom - 80 - top - 20, MAX_BOARD)
        side -= side % size
        self.board_rect = pygame.Rect(0, 0, side, side)
        self.board_rect.midtop = (rect.centerx, top + 10)
        board = self.board_rect

        best = state.best.get(size)
        stats = [
            ("Moves", str(state.moves)),
            ("Time", str(self.rules.format_time(self.seconds()))),
            ("Best", "–" if best is None else str(best)),
        ]
        column = pygame.Rect(board.x - 10, rect.y, board.width + 20, rect.height)
        ui.header(surface, column, f"{size * size - 1} Puzzle", stats)
        ui.board_frame(surface, board)

        pointed = self.pointed_tile()
        move = None
        if pointed is not None:
            # A copy, so a slide_line that changes its list can't move tiles by hovering.
            after = play.checked(self.rules.slide_line(list(tiles), pointed, size), "slide_line")
            move = self.find_move(tiles, after)
        selected = set(move.tiles) if move else set()

        cell = side / size
        pad = cell * 0.032
        clip = surface.get_clip()
        surface.set_clip(board.clip(clip))
        for index in range(size * size):
            row, col = divmod(index, size)
            slot = pygame.Rect(round(board.x + col * cell + pad), round(board.y + row * cell + pad), round(cell - 2 * pad), round(cell - 2 * pad))
            pygame.draw.rect(surface, theme.BOARD_LINE, slot, border_radius=round(slot.width * 0.14))
        for number, slide in self.slides.items():
            row, col = slide.at()
            self.draw_tile(surface, number, board.x + col * cell, board.y + row * cell, cell, pad, number in selected)
        surface.set_clip(clip)

        # The line under the board, and the controls.
        readout = "Click a tile or press an arrow key to slide it."
        last_move = self.find_move(state.previous, tiles) if state.previous is not None else None
        if pointed is not None:
            readout = describe_move(move, False) if move else f"Tile {tiles[pointed]} can’t reach the gap."
        elif last_move:
            readout = describe_move(last_move, True)
        ui.text(surface, readout, 16, theme.MUTED, (board.x - 10, board.bottom + 18))

        controls_y = board.bottom + 52
        label = ui.text(surface, "Size", 16, theme.MUTED, (board.x - 10, controls_y + 20), "midleft")
        for button, each in zip(self.size_buttons, SIZES):
            button.selected = each == size
        ui.layout_row(self.size_buttons, label.right + 10, controls_y, gap=6)
        self.restart_button.enabled = state.moves > 0
        ui.layout_row([self.restart_button, self.new_button], board.right + 10, controls_y, align="right")
        for button in [*self.size_buttons, self.restart_button, self.new_button]:
            button.draw(surface)

        if self.is_over() and self.solved_for > 0.5:
            lines = [f"Your time: {self.rules.format_time(self.seconds())}"]
            notes = ["It started out solved, so it", "doesn’t count for Best."] if state.started_solved else []
            badge = "New best" if state.is_record else None
            ui.result_panel(surface, board, "Solved!", lines, count(state.moves, "move"), badge, self.result_button, notes=notes)

    def draw_tile(self, surface: pygame.Surface, number: int, x: float, y: float, cell: float, pad: float, selected: bool) -> None:
        size = self.state.size
        # The color of the row the tile belongs in, worked out with your cell_of.
        home = self.rules.cell_of((number + size * size - 1) % (size * size), size)
        fill = ROW_COLORS[home.row] if 0 <= home.row < len(ROW_COLORS) else ROW_COLORS[0]
        if selected:
            fill = brighter(fill, 1.08)
        face = pygame.Rect(round(x + pad), round(y + pad), round(cell - 2 * pad), round(cell - 2 * pad))
        radius = round(face.width * 0.14)
        shadow = max(2, round(cell * 0.03))
        pygame.draw.rect(surface, brighter(fill, 0.82), face, border_radius=radius)
        pygame.draw.rect(surface, fill, (face.x, face.y, face.width, face.height - shadow), border_radius=radius)
        if selected:
            pygame.draw.rect(surface, theme.WHITE, face, width=3, border_radius=radius)
        ui.text(surface, str(number), round(cell * 0.42), theme.TEXT, face.center, "center", bold=True)
