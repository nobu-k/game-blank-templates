"""SameGame on the screen: the board, the numbers, the buttons and the animations."""

from __future__ import annotations

from types import ModuleType

import pygame

from games.samegame import state as play
from games.samegame.model import COLOR_COUNTS, COLS, ROWS, Cell, Tile
from games.shared import storage, theme, ui
from games.shared.app import GameApp

NAMES = ["red", "yellow", "blue", "green", "purple"]
SHAPES = ["circle", "diamond", "square", "triangle", "plus"]
ARROWS = {pygame.K_LEFT: (-1, 0), pygame.K_RIGHT: (1, 0), pygame.K_UP: (0, 1), pygame.K_DOWN: (0, -1)}
BEST_KEY = "samegame.best"


def count(amount: int, noun: str) -> str:
    return f"{amount} {noun}{'' if amount == 1 else 's'}"


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        best = {int(colors): score for colors, score in storage.load(BEST_KEY, {}).items()}
        self.state = play.start_game(4, play.create_board(rules, 4), {colors: best.get(colors, 0) for colors in COLOR_COUNTS})
        self.cursor: Cell | None = None
        self.keyboard = False
        self.positions: dict[int, list[float]] = {}
        self.popping: list[tuple[Tile, float, float, float]] = []
        self.over_for = 0.0
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.color_buttons = [self.color_button(colors) for colors in COLOR_COUNTS]
        self.undo_button = ui.Button("Undo", self.undo)
        self.restart_button = ui.Button("Restart", self.restart)
        self.new_button = ui.Button("New game", self.new_game)
        self.result_button = ui.Button("New game", self.new_game, primary=True)

    # Actions

    def color_button(self, colors: int) -> ui.Button:
        return ui.Button(str(colors), lambda: self.new_game(colors))

    def new_game(self, colors: int | None = None) -> None:
        self.state = play.new_game(self.rules, self.state, colors or self.state.colors)

    def undo(self) -> None:
        self.state = self.rules.undo(self.state)

    def restart(self) -> None:
        self.state = play.restart(self.state)

    def remove(self, cell: Cell) -> None:
        before = self.state.best
        self.state = play.remove(self.rules, self.state, cell)
        if self.state.best != before:
            storage.save(BEST_KEY, {str(colors): score for colors, score in self.state.best.items()})

    # What the cursor points at

    @property
    def board(self):
        return self.state.present.board

    def active_cell(self) -> Cell | None:
        if self.cursor is None:
            return None
        return self.rules.clamp_cell(self.board, self.cursor) if self.keyboard else self.cursor

    def selection(self) -> list[Tile]:
        cell = self.active_cell()
        return self.rules.group_at(self.board, cell) if cell else []

    def is_over(self) -> bool:
        return not self.rules.has_moves(self.board)

    def cell_at(self, pos: tuple[int, int]) -> Cell | None:
        rect = self.board_rect
        if not rect.collidepoint(pos):
            return None
        size = rect.width / COLS
        return Cell(int((pos[0] - rect.x) / size), int((rect.bottom - pos[1]) / size))

    # Input

    def handle_event(self, event: pygame.event.Event) -> None:
        buttons = [*self.color_buttons, self.undo_button, self.restart_button, self.new_button]
        if self.is_over() and self.over_for > 0.5:
            buttons.append(self.result_button)
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.MOUSEMOTION:
            self.cursor = self.cell_at(event.pos)
            self.keyboard = False
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            cell = self.cell_at(event.pos)
            if cell:
                self.remove(cell)
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.key in ARROWS:
            dx, dy = ARROWS[event.key]
            start = self.active_cell()
            if start is None:
                self.cursor = self.rules.clamp_cell(self.board, Cell(0, 0))
            else:
                start = self.rules.clamp_cell(self.board, start)
                self.cursor = self.rules.clamp_cell(self.board, Cell(start.col + dx, start.row + dy))
            self.keyboard = True
        elif event.key in (pygame.K_RETURN, pygame.K_SPACE) and self.active_cell():
            self.remove(self.active_cell())
        elif event.key == pygame.K_u or (event.key == pygame.K_z and event.mod & (pygame.KMOD_CTRL | pygame.KMOD_META)):
            self.undo()
        elif event.key == pygame.K_n:
            self.new_game()
        elif event.key == pygame.K_r:
            self.restart()

    # Animation

    def update(self, seconds: float) -> None:
        alive = {}
        for col, column in enumerate(self.board):
            for row, tile in enumerate(column):
                alive[tile.id] = (tile, col, row)
        for tile_id in list(self.positions):
            if tile_id not in alive:
                x, y = self.positions.pop(tile_id)
                gone = self.find_tile(tile_id)
                if gone:
                    self.popping.append((gone, x, y, 0.0))
        self.popping = [(tile, x, y, age + seconds) for tile, x, y, age in self.popping if age + seconds < 0.18]
        ease = min(1.0, seconds * 16)
        for tile_id, (tile, col, row) in alive.items():
            position = self.positions.setdefault(tile_id, [float(col), float(row)])
            position[0] += (col - position[0]) * ease
            position[1] += (row - position[1]) * ease
        self.last_alive = alive
        self.over_for = self.over_for + seconds if self.is_over() else 0.0

    def find_tile(self, tile_id: int) -> Tile | None:
        for turn in [*self.state.past, self.state.present]:
            for column in turn.board:
                for tile in column:
                    if tile.id == tile_id:
                        return tile
        previous = getattr(self, "last_alive", {}).get(tile_id)
        return previous[0] if previous else None

    # Drawing

    def describe(self, group: list[Tile]) -> str:
        if not group:
            return "Pick two or more matching tiles that touch."
        name = NAMES[group[0].color % len(NAMES)]
        if not self.rules.is_removable(group):
            return f"A single {name} tile can't be removed."
        return f"{count(len(group), name + ' tile')}, {count(self.rules.group_score(len(group)), 'point')}"

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        present = self.state.present
        stats = [
            ("Score", f"{present.score:,}"),
            ("Best", f"{self.state.best.get(self.state.colors, 0):,}"),
            ("Tiles", str(self.rules.count_tiles(self.board))),
        ]
        top = ui.header(surface, rect, "SameGame", stats) + 14
        bottom = rect.bottom - 40 - 40
        width = min(rect.width - 20, (bottom - top - 20) * COLS // ROWS)
        cell = width // COLS
        self.board_rect = pygame.Rect(0, 0, cell * COLS, cell * ROWS)
        self.board_rect.midtop = (rect.centerx, top + 10)
        ui.board_frame(surface, self.board_rect)

        group = self.selection()
        selected = {tile.id for tile in group} if self.rules.is_removable(group) else set()
        focused = None
        if self.keyboard and self.active_cell():
            focused = self.rules.tile_at(self.board, self.active_cell())

        for tile_id, (x, y) in self.positions.items():
            tile = self.last_alive[tile_id][0] if tile_id in getattr(self, "last_alive", {}) else None
            if tile:
                self.draw_tile(surface, tile, x, y, cell, 1.0, tile_id in selected, tile is focused)
        for tile, x, y, age in self.popping:
            self.draw_tile(surface, tile, x, y, cell, 1 - age / 0.18 * 0.7, False, False)

        left = self.board_rect.x
        ui.text(surface, self.describe(group), 16, theme.MUTED, (left, self.board_rect.bottom + 18))
        controls_y = self.board_rect.bottom + 52
        label = ui.text(surface, "Colors", 16, theme.MUTED, (left, controls_y + 20), "midleft")
        for button, colors in zip(self.color_buttons, COLOR_COUNTS):
            button.selected = colors == self.state.colors
        ui.layout_row(self.color_buttons, label.right + 10, controls_y, gap=6)
        self.undo_button.enabled = self.restart_button.enabled = bool(self.state.past)
        ui.layout_row([self.undo_button, self.restart_button, self.new_button], self.board_rect.right, controls_y, align="right")
        for button in [*self.color_buttons, self.undo_button, self.restart_button, self.new_button]:
            button.draw(surface)

        if self.is_over() and self.over_for > 0.5:
            tiles_left = self.rules.count_tiles(self.board)
            if tiles_left == 0:
                title, line = "Board cleared!", "1,000 point bonus included."
            else:
                title, line = "No moves left", f"{count(tiles_left, 'tile')} left."
            badge = "New best" if present.is_record else None
            ui.result_panel(surface, self.board_rect, title, [line], f"{present.score:,}", badge, self.result_button)

    def draw_tile(self, surface, tile: Tile, x: float, y: float, cell: int, scale: float, selected: bool, focused: bool) -> None:
        fill, ink = theme.PIECES[tile.color % len(theme.PIECES)]
        size = (cell - 4) * scale
        center = (self.board_rect.x + (x + 0.5) * cell, self.board_rect.bottom - (y + 0.5) * cell)
        face = pygame.Rect(0, 0, size, size)
        face.center = (round(center[0]), round(center[1]))
        radius = max(2, int(size * 0.22))
        pygame.draw.rect(surface, fill, face, border_radius=radius)
        if selected:
            pygame.draw.rect(surface, theme.WHITE, face, width=3, border_radius=radius)
        if focused:
            pygame.draw.rect(surface, theme.WHITE, face.inflate(4, 4), width=2, border_radius=radius + 2)
        ui.symbol(surface, SHAPES[tile.color % len(SHAPES)], theme.WHITE if selected else ink, face)
