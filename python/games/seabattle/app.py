"""Sea Battle on the screen: both grids side by side, the fleets, the shots,
the buttons and the computer. Every rule comes from self.rules, so this runs
on a learner's functions too."""

from __future__ import annotations

from dataclasses import dataclass
from types import ModuleType
from typing import NamedTuple

import pygame

from games.seabattle import saved, shapes
from games.seabattle import state as play
from games.seabattle.describe import COLUMN_NAMES, cell_name, name_of, ship_name, ship_with_length
from games.seabattle.model import FLEET, LEVELS, SIZE, Cell, GameState
from games.shared import theme, ui
from games.shared.app import GameApp

#: How long the computer seems to aim, in seconds.
COMPUTER_DELAY = 0.65
#: How long the last shot shows before the result covers the enemy's grid.
RESULT_DELAY = 0.7
SHOT_SECONDS = 0.22
LAST_SECONDS = 0.5
#: Between the two grids.
GAP = 24
#: Where the keyboard cursor starts: E5.
START = Cell(4, 4)
LEVEL_NAMES = {"easy": "Easy", "hard": "Hard"}
ARROWS = {pygame.K_LEFT: (-1, 0), pygame.K_RIGHT: (1, 0), pygame.K_UP: (0, -1), pygame.K_DOWN: (0, 1)}
ENTER = (pygame.K_RETURN, pygame.K_KP_ENTER, pygame.K_SPACE)
NOTE = "The enemy fleet hides here. Place your ships, then start the battle."


class Cursor(NamedTuple):
    #: "own" for your grid, "target" for the enemy's.
    side: str
    cell: Cell
    #: "mouse" or "keyboard".
    source: str
    #: How many ships you had placed when the cursor got here.
    placed: int


@dataclass
class View:
    """What the state looks like on the screen, worked out once for each state."""

    winner: str | None
    turn: str | None
    #: The shots at each grid with what they found, and the ships to draw.
    own_shots: list[tuple[Cell, str]]
    target_shots: list[tuple[Cell, str]]
    own_ships: list[tuple[list[Cell], str]]
    target_ships: list[tuple[list[Cell], str]]
    own_roster: list[str]
    target_roster: list[str]
    their_ships: str
    your_ships: str


def clamp(value: int) -> int:
    return max(0, min(value, SIZE - 1))


def wrap_lines(string: str, size: int, width: int, bold: bool = False) -> list[str]:
    """string broken into lines no wider than width."""
    lines: list[str] = []
    for word in string.split():
        if lines and ui.text_size(f"{lines[-1]} {word}", size, bold)[0] <= width:
            lines[-1] += f" {word}"
        else:
            lines.append(word)
    return lines


def balanced_lines(string: str, size: int, width: int, bold: bool = False) -> list[str]:
    """Like wrap_lines, with the lines about as long as each other."""
    lines = wrap_lines(string, size, width, bold)
    while width > 40 and len(wrap_lines(string, size, width - 10, bold)) == len(lines):
        width -= 10
    return wrap_lines(string, size, width, bold)


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state: GameState = play.start_game(rules, saved.load_level(), saved.load_tally())
        self.cursor: Cursor | None = None
        #: The grid the mouse was over last, to notice when it leaves.
        self.hovering: str | None = None
        #: The state the computer is aiming in, the square it picked, and for how long.
        self.plan_for: GameState | None = None
        self.plan = None
        self.aiming = 0.0
        #: The state in which the computer found no square to fire at, if any.
        self.stuck_on: GameState | None = None
        #: How long ago each shot at each grid was fired, oldest first.
        self.shot_ages: dict[str, list[float]] = {"own": [], "target": []}
        self.over_for = 0.0
        self.cell = 40
        self.margin = 28
        self.own_rect = pygame.Rect(0, 0, 0, 0)
        self.target_rect = pygame.Rect(0, 0, 0, 0)
        self.view_for: GameState | None = None
        self.cached_view: View | None = None
        self.level_buttons = [self.level_button(level) for level in LEVELS]
        self.turn_button = ui.Button("Turn", self.turn_ship)
        self.random_button = ui.Button("Random", self.random_fleet)
        self.undo_button = ui.Button("Undo", self.undo)
        self.start_button = ui.Button("Start battle", self.start_battle, primary=True)
        self.new_button = ui.Button("New game", self.new_game)
        self.again_button = ui.Button("Play again", self.new_game, primary=True)

    # Actions

    def level_button(self, level: str) -> ui.Button:
        return ui.Choice(LEVEL_NAMES[level], lambda: self.choose_level(level))

    def set_state(self, state: GameState) -> None:
        before, self.state = self.state, state
        if state.tally != before.tally:
            saved.save_tally(state.tally)
        if state.level != before.level:
            saved.save_level(state.level)

    def choose_level(self, level: str) -> None:
        self.set_state(play.choose_level(self.rules, self.state, level))

    def turn_ship(self) -> None:
        self.set_state(play.turn(self.state))

    def random_fleet(self) -> None:
        self.set_state(play.random_placement(self.rules, self.state))

    def undo(self) -> None:
        self.set_state(play.undo(self.state))

    def start_battle(self) -> None:
        self.set_state(play.start_battle(self.state))
        self.cursor = None

    def new_game(self) -> None:
        self.set_state(play.new_game(self.rules, self.state))
        self.cursor = None

    def place(self, cell: Cell) -> None:
        self.set_state(play.place(self.rules, self.state, cell))

    def fire(self, cell: Cell) -> None:
        self.set_state(play.fire(self.rules, self.state, cell))

    # What the state says

    def view(self) -> View:
        if self.view_for is not self.state:
            self.cached_view = self.work_out_view()
            self.view_for = self.state
        assert self.cached_view is not None
        return self.cached_view

    def work_out_view(self) -> View:
        rules, state = self.rules, self.state
        placing = state.phase == "placing"
        winner = play.winner_of(rules, state)
        player_fleet, computer_fleet = list(state.player_fleet), list(state.computer_fleet)
        player_shots, computer_shots = list(state.player_shots), list(state.computer_shots)

        def shots_at(fleet, shots):
            return [(cell, play.shot_result(rules, fleet, shots, cell)) for cell in shots]

        own_ships = [(rules.ship_cells(ship), "sunk" if not placing and rules.is_sunk(ship, computer_shots) else "afloat") for ship in player_fleet]
        target_ships = []
        if not placing:
            for ship in computer_fleet:
                if rules.is_sunk(ship, player_shots):
                    target_ships.append((rules.ship_cells(ship), "sunk"))
                elif winner is not None:
                    target_ships.append((rules.ship_cells(ship), "revealed"))

        def roster(fleet, shots, is_placing):
            statuses = []
            for index in range(len(FLEET)):
                ship = fleet[index] if index < len(fleet) else None
                if is_placing:
                    statuses.append("placed" if ship else "next" if index == len(fleet) else "waiting")
                else:
                    statuses.append("sunk" if ship and rules.is_sunk(ship, shots) else "afloat")
            return statuses

        return View(
            winner=winner,
            turn=play.whose_turn(rules, state),
            own_shots=shots_at(player_fleet, computer_shots),
            target_shots=shots_at(computer_fleet, player_shots),
            own_ships=own_ships,
            target_ships=target_ships,
            own_roster=roster(player_fleet, computer_shots, placing),
            target_roster=roster(computer_fleet, player_shots, False),
            their_ships=str(rules.ships_left(computer_fleet, player_shots)),
            your_ships=str(rules.ships_left(player_fleet, computer_shots)),
        )

    def is_placing(self) -> bool:
        return self.state.phase == "placing"

    def active_side(self) -> str | None:
        """Your grid while you place your fleet, the computer's grid in battle."""
        if self.is_placing():
            return "own"
        return "target" if self.view().turn == "player" else None

    def pointed(self) -> Cursor | None:
        """The cursor, if it's on the grid that takes clicks and keys now. Once
        a ship is placed, the next one shows up where the mouse goes next, not
        on top of it. The keyboard cursor stays."""
        cursor = self.cursor
        if cursor is None or cursor.side != self.active_side():
            return None
        if cursor.source != "keyboard" and cursor.placed != len(self.state.player_fleet):
            return None
        return cursor

    def ghost(self):
        """The ship you'd place where you point, if you're placing."""
        pointed = self.pointed()
        return play.next_ship(self.state, pointed.cell) if pointed and self.is_placing() else None

    def problem(self):
        ghost = self.ghost()
        return play.placement_problem(self.rules, ghost, self.state.player_fleet) if ghost else None

    def is_taken(self) -> bool:
        pointed = self.pointed()
        return pointed is not None and pointed.side == "target" and bool(self.rules.has_cell(list(self.state.player_shots), pointed.cell))

    def shown_cursor(self, side: str) -> tuple[Cell, str] | None:
        """The cursor drawn on a grid, and how: aim, taken or anchor."""
        pointed = self.pointed()
        if pointed is None or pointed.side != side:
            return None
        if side == "own":
            return (pointed.cell, "anchor") if pointed.source != "mouse" else None
        return pointed.cell, "taken" if self.is_taken() else "aim"

    def result_shows(self) -> bool:
        return self.view().winner is not None and self.over_for > RESULT_DELAY

    # What the line under the grids says

    def describe_player_shot(self) -> str:
        if not self.state.player_shots:
            return ""
        cell = self.state.player_shots[-1]
        where = cell_name(cell)
        fleet = list(self.state.computer_fleet)
        result = play.shot_result(self.rules, fleet, list(self.state.player_shots), cell)
        if result == "miss":
            return f"You fired at {where}: a miss."
        if result == "hit":
            return f"You fired at {where}: a hit!"
        ship = self.rules.ship_at(fleet, cell)
        return f"You fired at {where} and sank their {name_of(fleet, ship) if ship is not None else 'ship'}!"

    def describe_computer_shot(self) -> str:
        if not self.state.computer_shots:
            return ""
        cell = self.state.computer_shots[-1]
        where = cell_name(cell)
        fleet = list(self.state.player_fleet)
        result = play.shot_result(self.rules, fleet, list(self.state.computer_shots), cell)
        if result == "miss":
            return f"The computer fired at {where} and missed."
        ship = self.rules.ship_at(fleet, cell)
        name = name_of(fleet, ship) if ship is not None else "ship"
        if result == "hit":
            return f"The computer hit your {name} at {where}."
        return f"The computer sank your {name} at {where}."

    def describe_placing(self) -> str:
        index = len(self.state.player_fleet)
        name = ship_name(index)
        pointed = self.pointed()
        if self.ghost() and pointed:
            problem = self.problem()
            if problem == "off the grid":
                return f"The {name} doesn’t fit there: it would stick out of the grid."
            if problem == "touching":
                return f"The {name} can’t go there: ships can’t touch, not even at a corner."
            if pointed.source == "keyboard":
                return f"{cell_name(pointed.cell)}: press Enter to place your {name} here, or R to turn it."
        if index < len(FLEET):
            end = "left" if self.state.direction == "across" else "top"
            return f"Place your {ship_with_length(index)}: pick the square for its {end} end."
        return "Your fleet is ready. Start the battle, or change it with Random or Undo."

    def describe_battle(self) -> str:
        view = self.view()
        if view.winner == "player":
            return f"{self.describe_player_shot()} That was their last ship."
        if view.winner == "computer":
            return f"{self.describe_computer_shot()} That was your last ship."
        if not self.state.player_shots:
            return "The battle is on! Fire at the enemy waters: click a square, or use the arrow keys and Enter."
        parts = []
        pointed = self.pointed()
        last = self.state.player_shots[-1]
        if self.is_taken() and pointed and pointed.cell != last:
            parts.append(f"You fired at {cell_name(pointed.cell)} before.")
        elif pointed and pointed.source == "keyboard":
            parts.append(f"Aiming at {cell_name(pointed.cell)}.")
        parts.append(self.describe_player_shot())
        if view.turn == "computer":
            stuck = self.stuck_on is self.state
            parts.append("The computer can’t find a square to fire at." if stuck else "The computer is aiming…")
        else:
            parts.append(self.describe_computer_shot())
        return " ".join(part for part in parts if part)

    def readout(self) -> str:
        return self.describe_placing() if self.is_placing() else self.describe_battle()

    # Input

    def rect_of(self, side: str | None) -> pygame.Rect | None:
        return {"own": self.own_rect, "target": self.target_rect}.get(side or "")

    def cell_at(self, side: str, pos) -> Cell | None:
        """The square of a grid under pos, or None outside the squares."""
        rect = self.rect_of(side)
        if rect is None:
            return None
        col = (pos[0] - rect.x - self.margin) // self.cell
        row = (pos[1] - rect.y - self.margin) // self.cell
        return Cell(col, row) if 0 <= col < SIZE and 0 <= row < SIZE else None

    def point(self, side: str, cell: Cell | None, source: str) -> None:
        placed = len(self.state.player_fleet)
        if cell is None:
            self.cursor = None
        elif self.cursor != Cursor(side, cell, source, placed):
            self.cursor = Cursor(side, cell, source, placed)

    def pick(self, side: str, cell: Cell, source: str) -> None:
        if side == "own":
            self.place(cell)
        else:
            self.fire(cell)
            placed = len(self.state.player_fleet)
            self.cursor = Cursor(side, cell, source, placed) if source == "keyboard" else None

    def buttons(self) -> list[ui.Button]:
        buttons = list(self.level_buttons)
        if self.is_placing():
            buttons += [self.turn_button, self.random_button, self.undo_button, self.start_button]
        else:
            buttons.append(self.new_button)
        if self.result_shows():
            buttons.append(self.again_button)
        return buttons

    def handle_event(self, event: pygame.event.Event) -> None:
        if any(button.handle(event) for button in self.buttons()):
            return
        if event.type == pygame.MOUSEMOTION:
            self.mouse_moved(event.pos)
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            side = self.active_side()
            cell = self.cell_at(side, event.pos) if side else None
            if side and cell and not self.result_shows():
                self.pick(side, cell, "mouse")
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def mouse_moved(self, pos) -> None:
        side = self.active_side()
        rect = self.rect_of(side)
        if side and rect and rect.collidepoint(pos):
            cell = self.cell_at(side, pos)
            shown = self.shown_cursor(side)
            if cell is None or shown is None or shown[0] != cell:
                self.point(side, cell, "mouse")
            self.hovering = side
        elif self.hovering is not None:
            # The mouse left the grid it was over.
            if self.hovering == side:
                self.cursor = None
            self.hovering = None

    def handle_key(self, event: pygame.event.Event) -> None:
        side = self.active_side()
        if side is None:
            return
        shown = self.shown_cursor(side)
        if event.key in ARROWS:
            dx, dy = ARROWS[event.key]
            cell = Cell(clamp(shown[0].col + dx), clamp(shown[0].row + dy)) if shown else START
            self.point(side, cell, "keyboard")
        elif event.key in ENTER:
            if shown:
                self.pick(side, shown[0], "keyboard")
            else:
                self.point(side, START, "keyboard")
        elif event.key == pygame.K_r and side == "own":
            self.turn_ship()

    # Time

    def update(self, seconds: float) -> None:
        for side, shots in (("own", self.state.computer_shots), ("target", self.state.player_shots)):
            ages = self.shot_ages[side][: len(shots)]
            ages += [0.0] * (len(shots) - len(ages))
            self.shot_ages[side] = [min(age + seconds, 10.0) for age in ages]
        self.over_for = self.over_for + seconds if self.view().winner is not None else 0.0
        self.aim(seconds)

    def aim(self, seconds: float) -> None:
        """The computer works out its square at once, so that an error in a
        step shows straight away, and fires a moment later."""
        if self.view().turn != "computer":
            self.plan_for = None
            return
        state = self.state
        if self.plan_for is not state:
            self.plan_for = state
            self.plan = play.computer_target(self.rules, state.player_fleet, state.computer_shots, state.level)
            self.aiming = 0.0
        self.aiming += seconds
        if self.aiming < COMPUTER_DELAY or self.stuck_on is state:
            return
        if play.is_on_grid(self.plan):
            self.set_state(play.computer_fire(self.rules, state, self.plan))
        if self.state is state:
            self.stuck_on = state

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        view = self.view()
        score = self.state.tally[self.state.level]

        # Sizes: two square grids side by side, as big as fits above the controls.
        header_bottom = rect.y + 66
        frame_top = header_bottom + 40
        below = 12 + 24 + 16 + 40
        frame = max(220, min((rect.width - GAP) // 2, rect.bottom - frame_top - below))
        self.cell = int((frame - 20) / 10.7)
        self.margin = round(self.cell * 0.7)
        inner = self.margin + SIZE * self.cell
        frame = inner + 20
        width = frame * 2 + GAP
        left = rect.centerx - width // 2
        column = pygame.Rect(left, rect.y, width, rect.height)
        self.own_rect = pygame.Rect(left + 10, frame_top + 10, inner, inner)
        self.target_rect = pygame.Rect(left + frame + GAP + 10, frame_top + 10, inner, inner)

        stats = [
            ("Their ships", view.their_ships),
            ("Your ships", view.your_ships),
            ("Wins", str(score.wins)),
            ("Losses", str(score.losses)),
        ]
        ui.header(surface, column, "Sea Battle", stats)
        self.draw_sea(surface, "own", "Your fleet", view)
        self.draw_sea(surface, "target", "Enemy waters", view)

        y = frame_top + frame + 12
        ui.text(surface, self.readout(), 16, theme.MUTED, (left, y))
        self.draw_controls(surface, column, y + 24 + 16, view)

        if self.result_shows():
            won = view.winner == "player"
            title = "You win!" if won else "The computer wins"
            if won:
                line = f"You sank the enemy fleet with {len(self.state.player_shots)} shots."
            else:
                line = f"It sank your fleet with {len(self.state.computer_shots)} shots."
            ui.result_panel(surface, self.target_rect, title, [line], None, None, self.again_button)

    def draw_sea(self, surface: pygame.Surface, side: str, title: str, view: View) -> None:
        rect = self.own_rect if side == "own" else self.target_rect
        cell, margin = self.cell, self.margin
        unit = cell / 10
        frame = rect.inflate(20, 20)

        # The title and the list of ships beside it.
        middle = frame.y - 18
        ui.text(surface, title, 17, theme.TEXT, (frame.x, middle), "midleft", bold=True)
        roster = view.own_roster if side == "own" else view.target_roster
        images = [shapes.roster_image(length, status, 12) for length, status in zip(FLEET, roster)]
        x = frame.right - sum(image.get_width() for image in images) - 4 * (len(images) - 1)
        for image in images:
            surface.blit(image, (x, middle - image.get_height() // 2))
            x += image.get_width() + 4

        ui.board_frame(surface, rect)
        for index in range(SIZE):
            middle_of = margin + index * cell + cell / 2
            ui.text(surface, COLUMN_NAMES[index], round(4.1 * unit), shapes.LABEL, (rect.x + middle_of, rect.y + margin / 2), "center", bold=True)
            ui.text(surface, str(index + 1), round(4.1 * unit), shapes.LABEL, (rect.x + margin / 2, rect.y + middle_of), "center", bold=True)
        surface.blit(shapes.water_image(cell, margin), rect.topleft)
        origin = (rect.x + margin, rect.y + margin)

        def center(square: Cell) -> tuple[float, float]:
            return origin[0] + square.col * cell + cell / 2, origin[1] + square.row * cell + cell / 2

        ships = list(view.own_ships if side == "own" else view.target_ships)
        if side == "own":
            ghost = self.ghost()
            if ghost:
                ships.append((self.rules.ship_cells(ghost), "ghost" if self.problem() is None else "blocked"))
        for cells, look in ships:
            visible = play.on_grid(cells)
            if not visible:
                continue
            cols, rows = [each.col for each in visible], [each.row for each in visible]
            image = shapes.hull_image(max(cols) - min(cols) + 1, max(rows) - min(rows) + 1, look, unit)
            surface.blit(image, (origin[0] + min(cols) * cell - round(unit), origin[1] + min(rows) * cell - round(unit)))
            turret = shapes.LOOKS[look][4]
            if turret:
                dot = shapes.dot_image(turret, 1.25 * unit)
                for each in visible:
                    surface.blit(dot, dot.get_rect(center=tuple(map(round, center(each)))))

        shots = view.own_shots if side == "own" else view.target_shots
        ages = self.shot_ages[side]
        for index, (square, result) in enumerate(shots):
            if not play.is_on_grid(square):
                continue
            age = ages[index] if index < len(ages) else 1.0
            grow = theme.ease_out(age / SHOT_SECONDS)
            shapes.blit_scaled(surface, shapes.mark_image(result, unit), center(Cell(*square)), 0.3 + 0.7 * grow, grow)
        if shots and play.is_on_grid(shots[-1][0]):
            age = ages[-1] if ages else 1.0
            grow = theme.ease_out(age / LAST_SECONDS)
            shapes.blit_scaled(surface, shapes.mark_image("last", unit), center(Cell(*shots[-1][0])), 2 - grow, grow)

        shown = self.shown_cursor(side)
        if shown:
            surface.blit(shapes.mark_image(shown[1], unit), (origin[0] + shown[0].col * cell, origin[1] + shown[0].row * cell))

        if side == "target" and self.is_placing():
            shade = pygame.Surface(frame.size, pygame.SRCALPHA)
            pygame.draw.rect(shade, shapes.SHADE, shade.get_rect(), border_radius=14)
            surface.blit(shade, frame.topleft)
            lines = balanced_lines(NOTE, 16, frame.width - 64, bold=True)
            height = ui.text_size("Ag", 16, bold=True)[1] * 1.3
            top = frame.centery - height * len(lines) / 2
            for index, line in enumerate(lines):
                ui.text(surface, line, 16, shapes.HULL, (frame.centerx, round(top + (index + 0.5) * height)), "center", bold=True)

    def draw_controls(self, surface: pygame.Surface, column: pygame.Rect, y: int, view: View) -> None:
        level = LEVELS.index(self.state.level) if self.state.level in LEVELS else None
        ui.choice_row(surface, "Level", self.level_buttons, column.x, y, selected=level, enabled=view.turn is None)
        if self.is_placing():
            fleet = self.state.player_fleet
            complete = play.is_fleet_complete(fleet)
            self.turn_button.enabled = not complete
            self.undo_button.enabled = len(fleet) > 0
            self.start_button.enabled = complete
            actions = [self.turn_button, self.random_button, self.undo_button, self.start_button]
        else:
            actions = [self.new_button]
        ui.layout_row(actions, column.right, y, align="right")
        for button in actions:
            button.draw(surface)
