"""Checkers on the screen: the board, the piece counts, the choices and the
computer. Every rule comes from self.rules, so this runs on a learner's
functions too."""

from __future__ import annotations

import functools
import math
from dataclasses import dataclass
from types import ModuleType

import pygame
import pygame.gfxdraw

from games.checkers import saved
from games.checkers import state as play
from games.checkers.model import DRAW_TURNS, LEVELS, PLAYERS, SIZE, Cell, Direction, GameState, Move, Piece
from games.checkers.pieces import SQUARE_DARK, SQUARE_LIGHT, badge_image, blit_piece, crowning_image, piece_image
from games.shared import theme, ui
from games.shared.app import GameApp
from games.shared.theme import approach, ease_in, ease_in_out, ease_out, mix

#: How long the computer seems to think, in seconds.
COMPUTER_DELAY = 0.7
#: How long the computer waits between the hops of a jump.
HOP_DELAY = 0.45
#: How long the last move shows before the result covers the middle.
RESULT_DELAY = 0.8
#: After how many quiet turns the line under the board starts counting down to a draw.
DRAW_WARNING = DRAW_TURNS - 10
#: How far a piece moves under the mouse before it counts as dragged.
DRAG_START = 6
#: Where the keyboard cursor starts when no piece can move.
CORNER = Cell(0, SIZE - 1)
#: The dark squares the latest move went from and to stay a little lighter.
SQUARE_LAST = (34, 57, 74)
#: How much of its square a piece fills.
PIECE = 0.82
# How long the animations take, in seconds.
SLIDE_TIME = 0.24
HOP_TIME = 0.34
DROP_TIME = 0.16
GONE_DELAY, GONE_TIME = 0.15, 0.24
CROWN_DELAY, CROWN_TIME = 0.26, 0.32
#: A target ring grows for this long, then shrinks for as long.
PULSE_TIME = 0.9
LEVEL_NAMES = {"easy": "Easy", "medium": "Medium"}
COLOR_NAMES = {"yellow": "Yellow", "blue": "Blue"}
ARROWS = {
    pygame.K_LEFT: Direction(-1, 0),
    pygame.K_RIGHT: Direction(1, 0),
    pygame.K_UP: Direction(0, -1),
    pygame.K_DOWN: Direction(0, 1),
}
ENTER = (pygame.K_RETURN, pygame.K_KP_ENTER, pygame.K_SPACE)


def cubic_bezier(x1: float, y1: float, x2: float, y2: float):
    """The CSS timing function cubic-bezier(x1, y1, x2, y2), for t from 0 to 1."""

    def at(t: float) -> float:
        if t <= 0:
            return 0.0
        if t >= 1:
            return 1.0
        low, high = 0.0, 1.0
        for _ in range(24):
            s = (low + high) / 2
            if 3 * (1 - s) ** 2 * s * x1 + 3 * (1 - s) * s**2 * x2 + s**3 < t:
                low = s
            else:
                high = s
        s = (low + high) / 2
        return 3 * (1 - s) ** 2 * s * y1 + 3 * (1 - s) * s**2 * y2 + s**3

    return at


#: Moves start and stop gently.
MOVE_EASE = cubic_bezier(0.3, 0, 0.3, 1)
#: A new crown comes down a little too far, then settles.
CROWN_EASE = cubic_bezier(0.3, 0, 0.3, 1.5)


def name(cell: Cell) -> str:
    return f"row {cell.row + 1}, column {cell.col + 1}"


def piece_name(piece: Piece) -> str:
    return f"a {piece.player} {'king' if piece.is_king else 'piece'}"


@dataclass
class Press:
    """The mouse button, down on the board."""

    cell: Cell
    pos: tuple[int, int]
    #: Whether it went down on a piece that may be dragged.
    on_piece: bool
    dragging: bool = False


@dataclass
class Drag:
    from_: Cell
    dx: float
    dy: float
    #: The cell under the mouse.
    over: Cell | None


class View:
    """What the rules say about the game now. Worked out once for each state,
    since every frame needs it."""

    def __init__(self, rules: ModuleType, state: GameState) -> None:
        self.counts = play.as_counts(rules.count_pieces(play.copy_board(state.board)), "count_pieces")
        self.is_draw = play.is_draw(state)
        self.winner = play.winner_of(rules, state)
        self.is_over = self.is_draw or self.winner is not None
        self.is_computers_turn = play.is_computers_turn(state)
        #: Whose pieces clicks move now, or None while clicks do nothing.
        self.human_turn = None if self.is_over or self.is_computers_turn else state.turn
        #: The moves human_turn may make.
        self.moves: list[Move] = play.current_moves(rules, state) if self.human_turn is not None else []
        self.movable = {move.from_ for move in self.moves}
        #: The picked piece, where it may go, and which ways it may move.
        self.active = state.picked if self.human_turn is not None else None
        self.active_piece = play.square_at(state.board, self.active) if self.active is not None else None
        self.targets = [move for move in self.moves if move.from_ == self.active] if self.active is not None else []
        self.directions: list[Direction] = []
        if self.active_piece is not None:
            self.directions = play.as_directions(rules.forward_directions(self.active_piece), "forward_directions")


@functools.lru_cache(maxsize=64)
def ring_image(radius: float, width: float, color: tuple) -> pygame.Surface:
    """A smooth ring: radius to the middle of its line, color with its alpha."""
    size = math.ceil(2 * radius + width + 4)

    def paint(big: pygame.Surface, scale: int) -> None:
        pygame.draw.circle(big, color, (size * scale / 2, size * scale / 2), (radius + width / 2) * scale, width=max(1, round(width * scale)))

    return ui.smooth((size, size), paint, background=color[:3])


@functools.lru_cache(maxsize=16)
def target_image(diameter: int, aimed: bool) -> pygame.Surface:
    """Where the picked piece may go: a dashed green ring with a dot inside,
    or a solid white one for the square the mouse or the cursor is on."""
    size = diameter + 4
    color = theme.WHITE if aimed else theme.GREEN
    width = 3

    def paint(big: pygame.Surface, scale: int) -> None:
        middle = (size * scale / 2, size * scale / 2)
        radius = (diameter / 2 - width / 2) * scale
        if aimed:
            pygame.draw.circle(big, color, middle, radius + width * scale / 2, width=width * scale)
        else:
            ui.dashed_circle(big, color, middle, radius, width * scale, 6.5 * scale, 4.5 * scale)
        pygame.draw.circle(big, color, middle, diameter * 0.127 * scale)

    return ui.smooth((size, size), paint, background=SQUARE_DARK)


@functools.lru_cache(maxsize=16)
def cross_image(size: int) -> pygame.Surface:
    """The cross on the piece a jump would take: the web's 24 x 24 picture, size pixels wide."""

    def paint(big: pygame.Surface, scale: int) -> None:
        unit = size * scale / 24
        width = 3.5 * unit
        for start, end in (((7.5, 7.5), (16.5, 16.5)), ((16.5, 7.5), (7.5, 16.5))):
            a = (start[0] * unit, start[1] * unit)
            b = (end[0] * unit, end[1] * unit)
            pygame.draw.line(big, theme.WHITE, a, b, max(1, round(width)))
            for point in (a, b):
                pygame.draw.circle(big, theme.WHITE, point, width / 2)

    return ui.smooth((size, size), paint, background=theme.WHITE)


def badge_icon(player: str):
    """Draws a piece on a dark square in front of a name in the header."""

    def draw(surface: pygame.Surface, center, size: int) -> None:
        image = badge_image(Piece(player, False), size + 1, 4, 1)
        surface.blit(image, image.get_rect(center=(round(center[0]), round(center[1]))))

    return draw


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        players, level = saved.load_options()
        #: Which squares are dark, as is_dark_square says, row by row.
        self.dark = [[bool(rules.is_dark_square(Cell(col, row))) for col in range(SIZE)] for row in range(SIZE)]
        self.state = play.start_game(rules, players, level)
        self._view: View | None = None
        self._view_of: GameState | None = None
        #: The square picked with the keyboard, or None while the mouse is used.
        self.cursor: Cell | None = None
        self.hovered: Cell | None = None
        self.press: Press | None = None
        self.drag: Drag | None = None
        #: The last move made by dragging, which needs no slide to get there.
        self.dropped: tuple[Cell, Cell] | None = None
        #: A piece let go of somewhere it can't go, sliding back: its cell, how far off it was, and for how long.
        self.returning: tuple[Cell, float, float, float] | None = None
        #: The state the computer is thinking about, the move it picked, and for how long.
        self.plan_for: GameState | None = None
        self.plan: Move | None = None
        self.thinking = 0.0
        #: The state in which the computer found no move to make, if any.
        self.stuck_on: GameState | None = None
        # Animations: how long ago the latest move was made, and the fades.
        self.seen_count = 0
        self.move_age = 10.0
        self.clock = 0.0
        self.last_fade = [[0.0] * SIZE for _ in range(SIZE)]
        self.turn_fade = {player: 1.0 if player == self.state.turn else 0.0 for player in PLAYERS}
        self.lift: dict[Cell, float] = {}
        self.arrows_for: Cell | None = None
        self.arrows_age = 1.0
        self.over_for = 0.0
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.player_buttons = [self.players_button(count) for count in (1, 2)]
        self.level_buttons = [self.level_button(level) for level in LEVELS]
        self.new_button = ui.Button("New game", self.new_game)
        self.again_button = ui.Button("Play again", self.new_game, primary=True)

    # Actions

    def players_button(self, count: int) -> ui.Button:
        return ui.Choice(str(count), lambda: self.choose_players(count))

    def level_button(self, level: str) -> ui.Button:
        return ui.Choice(LEVEL_NAMES[level], lambda: self.choose_level(level))

    def choose_players(self, players: int) -> None:
        self.state = play.choose_players(self.rules, self.state, players)
        saved.save_options(self.state.players, self.state.level)

    def choose_level(self, level: str) -> None:
        self.state = play.choose_level(self.rules, self.state, level)
        saved.save_options(self.state.players, self.state.level)

    def new_game(self) -> None:
        self.state = play.new_game(self.rules, self.state)

    def pick(self, cell: Cell) -> None:
        self.state = play.pick(self.rules, self.state, cell)

    def drop(self, from_: Cell, to: Cell) -> None:
        self.state = play.drop(self.rules, self.state, from_, to)

    def let_go(self) -> None:
        self.state = play.let_go(self.state)

    # What the board says

    @property
    def board(self):
        return self.state.board

    def view(self) -> View:
        if self._view_of is not self.state:
            self._view = View(self.rules, self.state)
            self._view_of = self.state
        return self._view

    def is_mine(self, cell: Cell) -> bool:
        """Whether the piece on cell belongs to the player whose clicks count now."""
        view = self.view()
        piece = play.square_at(self.board, cell)
        chain = self.state.chain
        return view.human_turn is not None and piece is not None and piece.player == view.human_turn and (chain is None or chain == cell)

    def aimed(self) -> Move | None:
        """The move to the square aimed at: under a dragged piece, the cursor or the mouse."""
        view = self.view()
        if view.human_turn is None:
            return None
        aim = self.drag.over if self.drag is not None else (self.cursor if self.cursor is not None else self.hovered)
        return next((move for move in view.targets if move.to == aim), None) if aim is not None else None

    def result_shows(self) -> bool:
        return self.view().is_over and self.over_for > RESULT_DELAY

    def name_of(self, player: str) -> str:
        """"You" and "The computer" with 1 player, the colors with 2."""
        if self.state.players == 2:
            return COLOR_NAMES[player]
        return "You" if player == "yellow" else "The computer"

    def title(self) -> str:
        winner = self.view().winner
        if winner is None:
            return "It’s a draw"
        if self.state.players == 2:
            return f"{COLOR_NAMES[winner]} wins!"
        return "You win!" if winner == "yellow" else "The computer wins"

    def describe_end(self) -> str:
        winner = self.view().winner
        if winner is None:
            return f"{DRAW_TURNS} turns without a capture, with only kings moving."
        loser = play.other_player(winner)
        you = self.state.players == 1 and loser == "yellow"
        if not play.has_pieces(self.board, loser):
            return "You have no pieces left." if you else f"{self.name_of(loser)} has no pieces left."
        return "You can’t move." if you else f"{self.name_of(loser)} can’t move."

    def describe_news(self) -> str:
        """What the latest move did, such as "Blue took a yellow piece."."""
        last = self.state.last_move
        if self.view().is_over or last is None:
            return ""
        who = self.name_of(last.player)
        did = f"{who} took {piece_name(last.taken)}" if last.taken is not None else f"{who} moved"
        return f"{did} and got a king. " if last.crowned else f"{did}. "

    def describe_prompt(self) -> str:
        """What to do now, or how the game ended."""
        view = self.view()
        if view.is_over:
            title = self.title()
            return f"{title}{'' if title.endswith('!') else '.'} {self.describe_end()}"
        parts = []
        you = self.state.players == 1
        turn = self.state.turn
        if view.is_computers_turn:
            if self.stuck_on is self.state:
                parts.append("The computer can’t find a move.")
            elif self.state.chain is not None:
                parts.append("It jumps on…")
            else:
                parts.append("The computer is thinking…")
        elif self.state.chain is not None:
            parts.append("Keep jumping with the same piece." if you else f"{self.name_of(turn)} must keep jumping with the same piece.")
        elif not view.moves:
            parts.append("You have no move." if you else f"{self.name_of(turn)} has no move.")
        elif all(move.captured is not None for move in view.moves):
            parts.append("You must jump." if you else f"{self.name_of(turn)} must jump.")
        elif self.state.last_move is None:
            parts.append("You play yellow and go first." if you else "Yellow goes first.")
        else:
            parts.append("Your turn." if you else f"{self.name_of(turn)}’s turn.")
        if self.state.quiet_turns >= DRAW_WARNING:
            parts.append(f"A draw in {DRAW_TURNS - self.state.quiet_turns} turns without a capture.")
        return " ".join(parts)

    def describe_focus(self) -> str:
        """What the cursor is on, or what the picked piece can do."""
        view = self.view()
        aimed = self.aimed()
        if self.cursor is not None:
            where = name(self.cursor).capitalize()
            if aimed is not None:
                if aimed.captured is not None:
                    return f"{where}: jump here, taking the piece on {name(aimed.captured)}. "
                return f"{where}: move here. "
            piece = play.square_at(self.board, self.cursor)
            return f"{where}: empty. " if piece is None else f"{where}: {piece_name(piece)}. "
        if view.active is None or view.active_piece is None:
            return ""
        if aimed is not None:
            if aimed.captured is not None:
                return f"Jump to {name(aimed.to)}, taking the piece on {name(aimed.captured)}. "
            return f"Move to {name(aimed.to)}. "
        if not view.targets:
            return "This piece can’t move now. "
        if self.state.chain is not None:
            return ""
        return "Click a marked square, or drag the piece there. "

    def readout(self) -> str:
        return (self.describe_focus() or self.describe_news()) + self.describe_prompt()

    # Input

    def square_rect(self, cell: Cell) -> pygame.Rect:
        board = self.board_rect
        left = board.x + round(cell.col * board.width / SIZE)
        top = board.y + round(cell.row * board.height / SIZE)
        right = board.x + round((cell.col + 1) * board.width / SIZE)
        bottom = board.y + round((cell.row + 1) * board.height / SIZE)
        return pygame.Rect(left, top, right - left, bottom - top)

    def cell_at(self, pos) -> Cell | None:
        if not self.board_rect.collidepoint(pos):
            return None
        col = (pos[0] - self.board_rect.x) * SIZE // self.board_rect.width
        row = (pos[1] - self.board_rect.y) * SIZE // self.board_rect.height
        return Cell(int(col), int(row))

    def start_cursor(self) -> Cell:
        view = self.view()
        if view.active is not None:
            return view.active
        return view.moves[0].from_ if view.moves else CORNER

    def handle_event(self, event: pygame.event.Event) -> None:
        buttons = [*self.player_buttons, self.new_button]
        if self.state.players == 1:
            buttons += self.level_buttons
        if self.result_shows():
            buttons.append(self.again_button)
        if event.type == pygame.MOUSEBUTTONDOWN and not self.board_rect.collidepoint(event.pos):
            self.cursor = None
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.MOUSEMOTION:
            self.mouse_moved(event.pos)
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            self.mouse_down(event.pos)
        elif event.type == pygame.MOUSEBUTTONUP and event.button == 1:
            self.mouse_up(event.pos)
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def mouse_down(self, pos) -> None:
        cell = self.cell_at(pos)
        if cell is None or self.result_shows():
            return
        on_piece = self.is_mine(cell) and cell in self.view().movable
        self.press = Press(cell, pos, on_piece)
        self.cursor = None

    def mouse_moved(self, pos) -> None:
        cell = self.cell_at(pos)
        self.hovered = cell
        if cell is not None:
            self.cursor = None
        press = self.press
        if press is None or not press.on_piece:
            return
        dx, dy = pos[0] - press.pos[0], pos[1] - press.pos[1]
        if not press.dragging and math.hypot(dx, dy) < DRAG_START:
            return
        if not press.dragging:
            press.dragging = True
            if self.state.picked != press.cell:
                self.pick(press.cell)
        self.drag = Drag(press.cell, dx, dy, cell)

    def mouse_up(self, pos) -> None:
        press, self.press = self.press, None
        if press is None:
            return
        cell = self.cell_at(pos)
        if press.dragging:
            drag, self.drag = self.drag, None
            before = self.state.last_move
            if cell is not None and cell != press.cell:
                self.dropped = (press.cell, cell)
                self.drop(press.cell, cell)
            if self.state.last_move is before and drag is not None:
                # It can't go there: it slides back.
                self.returning = (press.cell, drag.dx, drag.dy, 0.0)
            return
        if cell is not None and cell == press.cell:
            self.dropped = None
            self.pick(cell)

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.key in ARROWS:
            if self.cursor is None:
                self.cursor = self.start_cursor()
            else:
                step = ARROWS[event.key]
                moved = Cell(self.cursor.col + step.col, self.cursor.row + step.row)
                if play.is_on_board(moved):
                    self.cursor = moved
        elif event.key in ENTER:
            if self.result_shows():
                self.new_game()
            elif self.cursor is None:
                self.cursor = self.start_cursor()
            else:
                self.dropped = None
                self.pick(self.cursor)
        elif event.key == pygame.K_ESCAPE:
            self.let_go()

    # Time

    def update(self, seconds: float) -> None:
        view = self.view()
        self.clock += seconds
        last = self.state.last_move
        count = last.count if last is not None else 0
        if count != self.seen_count:
            self.seen_count = count
            self.move_age = 0.0
        else:
            self.move_age += seconds

        for row in range(SIZE):
            for col in range(SIZE):
                is_last = last is not None and (col, row) in (last.move.from_, last.move.to)
                self.last_fade[row][col] = approach(self.last_fade[row][col], 1.0 if is_last else 0.0, seconds / 0.16)
        for player in PLAYERS:
            shown = self.state.turn == player and not view.is_over
            self.turn_fade[player] = approach(self.turn_fade[player], 1.0 if shown else 0.0, seconds / 0.16)
        self.lift = {
            cell: approach(self.lift.get(cell, 0.0), 1.0 if cell == view.active else 0.0, seconds / 0.12)
            for cell in {*self.lift, *([view.active] if view.active is not None else [])}
        }
        self.lift = {cell: amount for cell, amount in self.lift.items() if amount > 0 or cell == view.active}
        if view.active != self.arrows_for:
            self.arrows_for = view.active
            self.arrows_age = 0.0
        else:
            self.arrows_age += seconds
        if self.returning is not None:
            cell, dx, dy, age = self.returning
            self.returning = (cell, dx, dy, age + seconds) if age + seconds < DROP_TIME else None
        self.over_for = self.over_for + seconds if view.is_over else 0.0

        self.think(seconds)

    def think(self, seconds: float) -> None:
        """The computer works out its move at once, so that an error in a step
        shows straight away, and makes it a moment later."""
        view = self.view()
        if not view.is_computers_turn or view.is_over:
            self.plan_for = None
            return
        if self.plan_for is not self.state:
            self.plan_for = self.state
            self.plan = play.computer_move(self.rules, self.state)
            self.thinking = 0.0
        self.thinking += seconds
        delay = COMPUTER_DELAY if self.state.chain is None else HOP_DELAY
        if self.thinking < delay or self.stuck_on is self.state:
            return
        if self.plan is not None:
            before = self.state
            self.state = play.computer(self.rules, self.state, self.plan)
            if self.state is not before:
                return
        self.stuck_on = self.state

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        view = self.view()
        line = ui.text_size("Ag", 16)[1]
        # The board gets whatever room the header, two lines of readout and the controls leave.
        below = 10 + 22 + 2 * line + 8 + 40 + 12 + 40
        size = max(200, min(560, rect.width - 20, rect.bottom - (rect.y + 66 + 14 + 10) - below))
        column = pygame.Rect(0, rect.y, size + 20, rect.height)
        column.centerx = rect.centerx
        top = ui.header(surface, column, "Checkers", self.stats(view)) + 14
        self.board_rect = pygame.Rect(column.x + 10, top + 10, size, size)
        ui.board_frame(surface, self.board_rect)
        if self.cursor is not None:
            pygame.draw.rect(surface, theme.ACCENT, self.board_rect.inflate(32, 32), width=3, border_radius=19)
        self.draw_board(surface, view)

        readout = ui.text(surface, self.readout(), 16, theme.MUTED, (column.x, self.board_rect.bottom + 22), wrap=column.width)
        self.draw_controls(surface, column, max(self.board_rect.bottom + 22 + 2 * line + 8, readout.bottom + 8))

        if self.result_shows():
            picture = None
            if view.winner is not None:
                king = badge_image(Piece(view.winner, True), 48, 10, 4)
                picture = ui.Picture(48, 48, lambda surface, rect: surface.blit(king, rect))
            ui.result_panel(surface, self.board_rect, self.title(), [self.describe_end()], None, None, self.again_button, picture=picture)

    def stats(self, view: View) -> list[ui.Stat]:
        """The piece counts, each with a piece beside its name, and a line under the one whose turn it is."""
        stats = []
        for player in PLAYERS:
            label = "Computer" if self.state.players == 1 and player == "blue" else self.name_of(player)
            stats.append(ui.Stat(label, str(view.counts[player]), icon=badge_icon(player), active=self.turn_fade[player]))
        return stats

    def draw_board(self, surface: pygame.Surface, view: View) -> None:
        board = self.board
        last = self.state.last_move
        square = self.board_rect.width / SIZE
        corners = {
            Cell(0, 0): "border_top_left_radius",
            Cell(SIZE - 1, 0): "border_top_right_radius",
            Cell(0, SIZE - 1): "border_bottom_left_radius",
            Cell(SIZE - 1, SIZE - 1): "border_bottom_right_radius",
        }
        for cell in play.CELLS:
            rect = self.square_rect(cell)
            color = SQUARE_LIGHT
            if self.dark[cell.row][cell.col]:
                color = mix(SQUARE_DARK, SQUARE_LAST, self.last_fade[cell.row][cell.col])
            radius = {corners[cell]: 6} if cell in corners else {}
            pygame.draw.rect(surface, color, rect, **radius)

        aimed = self.aimed()
        for move in view.targets:
            self.draw_target(surface, move, aimed is not None and move.to == aimed.to, square)

        surface.set_clip(self.board_rect)
        # The piece a jump just took, fading out where it was.
        if last is not None and last.taken is not None and last.move.captured is not None:
            captured = last.move.captured
            if play.is_on_board(captured) and play.square_at(board, captured) is None:
                fade = ease_in((self.move_age - GONE_DELAY) / GONE_TIME)
                image = piece_image(last.taken, round(square * PIECE))
                blit_piece(surface, image, self.square_rect(captured).center, 1 - 0.7 * fade, 1 - fade)
        layers: list[tuple[int, Cell, Piece]] = []
        for cell in play.CELLS:
            piece = play.square_at(board, cell)
            if piece is not None:
                layers.append((self.layer_of(cell, view), cell, piece))
        for _, cell, piece in sorted(layers, key=lambda layer: layer[0]):
            self.draw_piece(surface, view, cell, piece, square, aimed)
        surface.set_clip(None)

        if self.cursor is not None:
            rect = self.square_rect(self.cursor)
            pygame.draw.rect(surface, theme.WHITE, rect.inflate(2, 2), width=3, border_radius=round(rect.width * 0.12) + 3)

    def layer_of(self, cell: Cell, view: View) -> int:
        """Which pieces go on top: dragged, then moving, then picked up."""
        if self.drag is not None and self.drag.from_ == cell:
            return 5
        last = self.state.last_move
        if last is not None and last.move.to == cell and self.move_age < HOP_TIME:
            return 3
        if cell == view.active or (self.returning is not None and self.returning[0] == cell):
            return 2
        return 0

    def draw_target(self, surface: pygame.Surface, move: Move, aimed: bool, square: float) -> None:
        image = target_image(round(square * 0.52), aimed)
        scale = 1.0
        if not aimed:
            phase = (self.clock / PULSE_TIME) % 2
            scale = 1 + 0.12 * ease_in_out(phase if phase < 1 else 2 - phase)
        blit_piece(surface, image, self.square_rect(move.to).center, scale)

    def draw_piece(self, surface: pygame.Surface, view: View, cell: Cell, piece: Piece, square: float, aimed: Move | None) -> None:
        center = pygame.Vector2(self.square_rect(cell).center)
        size = round(square * PIECE)
        scale = 1 + 0.08 * ease_out(self.lift.get(cell, 0.0))
        lifted = cell == view.active
        crown = None
        last = self.state.last_move
        if last is not None and last.move.to == cell:
            from_ = last.move.from_
            age = self.move_age
            if self.dropped == (from_, cell):
                scale = 1.18 - 0.18 * ease_out(age / DROP_TIME)
                delay = CROWN_DELAY
            else:
                hopping = last.move.captured is not None
                duration = HOP_TIME if hopping else SLIDE_TIME
                t = age / duration
                center += pygame.Vector2(from_.col - cell.col, from_.row - cell.row) * square * (1 - MOVE_EASE(t))
                if hopping and t < 1:
                    scale *= 1 + 0.3 * (MOVE_EASE(t * 2) if t < 0.5 else 1 - MOVE_EASE(t * 2 - 1))
                delay = CROWN_DELAY + (0.1 if hopping else 0.0)
            if last.crowned and piece.is_king and age < delay + CROWN_TIME:
                crown = CROWN_EASE((age - delay) / CROWN_TIME) if age > delay else 0.0
        if self.returning is not None and self.returning[0] == cell:
            _, dx, dy, age = self.returning
            center += pygame.Vector2(dx, dy) * (1 - ease_out(age / DROP_TIME))
        if self.drag is not None and self.drag.from_ == cell:
            center += pygame.Vector2(self.drag.dx, self.drag.dy)
            scale = 1.18
            lifted = True

        turn = view.human_turn
        movable = turn is not None and piece.player == turn and cell in view.movable
        if movable and not lifted:
            # The pieces that can move now wear a soft ring.
            ring = ring_image(square * 0.45 + 1.5, 3, (255, 255, 255, 71))
            blit_piece(surface, ring, center, scale)
        if lifted:
            ring = ring_image(square * 0.43 + 1.5, 3, (255, 255, 255, 255))
            blit_piece(surface, ring, center, scale)

        taken = aimed is not None and aimed.captured == cell
        bright = movable and not lifted and self.hovered == cell and self.drag is None and self.cursor is None
        if crown is not None:
            image = crowning_image(piece, size, crown)
        else:
            image = piece_image(piece, size, lifted=lifted, bright=bright)
        blit_piece(surface, image, center, scale, 0.55 if taken else 1.0)
        if taken:
            blit_piece(surface, cross_image(round(square * 0.46)), center, scale)
        if lifted and cell == view.active:
            self.draw_arrows(surface, view.directions, center, square * scale)

    def draw_arrows(self, surface: pygame.Surface, directions: list[Direction], center, square: float) -> None:
        """Small arrows at the corners of the picked piece: the ways it may go."""
        alpha = round(255 * 0.85 * ease_out(self.arrows_age / 0.16))
        width, height = square * 0.2, square * 0.15
        for direction in directions:
            col = (direction.col > 0) - (direction.col < 0)
            row = (direction.row > 0) - (direction.row < 0)
            if col == 0 and row == 0:
                continue
            angle = math.atan2(row, col) + math.pi / 2
            middle = (center[0] + col * square * 0.4, center[1] + row * square * 0.4)
            points = []
            for x, y in ((0, -height / 2), (width / 2, height / 2), (-width / 2, height / 2)):
                points.append(
                    (middle[0] + x * math.cos(angle) - y * math.sin(angle), middle[1] + x * math.sin(angle) + y * math.cos(angle))
                )
            pygame.gfxdraw.aapolygon(surface, points, (255, 255, 255, alpha))
            pygame.gfxdraw.filled_polygon(surface, points, (255, 255, 255, alpha))

    def draw_controls(self, surface: pygame.Surface, column: pygame.Rect, y: int) -> None:
        ui.choice_row(surface, "Players", self.player_buttons, column.x, y, selected=self.state.players - 1)
        level = LEVELS.index(self.state.level)
        ui.choice_row(surface, "Level", self.level_buttons, column.right, y, selected=level, enabled=self.state.players == 1, align="right")

        ui.layout_row([self.new_button], column.right, y + 52, align="right")
        self.new_button.draw(surface)
