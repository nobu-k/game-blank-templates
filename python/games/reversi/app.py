"""Reversi on the screen: the board, the disc counts, the choices and the computer.
Every rule comes from self.rules, so this runs on a learner's functions too."""

from __future__ import annotations

from types import ModuleType

import pygame

from games.reversi import saved
from games.reversi import state as play
from games.reversi.discs import badge_image, blit_disc
from games.reversi.model import LEVELS, PLAYERS, SIZE, Cell, Direction, GameState
from games.shared import theme, ui
from games.shared.theme import approach, ease_in, ease_out, mix
from games.shared.app import GameApp

#: How long the computer seems to think, in seconds.
COMPUTER_DELAY = 0.7
#: How long the last flips show before the result covers the middle.
RESULT_DELAY = 0.9
#: How much later each disc in a line flips than the one before it, in seconds.
FLIP_STAGGER = 0.07
#: How long each half of a flip takes: the old disc narrowing, the new one widening.
FLIP_TIME = 0.13
PLACE_TIME = 0.22
LEVEL_NAMES = {"easy": "Easy", "medium": "Medium", "hard": "Hard"}
COLOR_NAMES = {"yellow": "Yellow", "purple": "Purple"}
ARROWS = {
    pygame.K_LEFT: Direction(-1, 0),
    pygame.K_RIGHT: Direction(1, 0),
    pygame.K_UP: Direction(0, -1),
    pygame.K_DOWN: Direction(0, 1),
}
ENTER = (pygame.K_RETURN, pygame.K_KP_ENTER, pygame.K_SPACE)
#: Where the keyboard cursor starts when there's no move to start on.
MIDDLE = Cell(SIZE // 2 - 1, SIZE // 2 - 1)
SQUARE = theme.BOARD_LINE
#: The square of the latest disc stays a little lighter.
SQUARE_LAST = (47, 71, 91)
GAP = 4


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


#: A new disc grows a little too big, then settles.
PLACE_EASE = cubic_bezier(0.3, 0, 0.3, 1.4)


def distance(a: Cell, b: Cell) -> int:
    """How many steps apart two cells are, diagonals included."""
    return max(abs(a.col - b.col), abs(a.row - b.row))


def count(amount: int, noun: str) -> str:
    return f"{amount} {noun}{'' if amount == 1 else 's'}"


class View:
    """What the rules say about the board now. Worked out once for each state,
    since every frame needs it."""

    def __init__(self, rules: ModuleType, state: GameState) -> None:
        board = state.board
        self.pieces = [[_piece(rules, board, Cell(col, row)) for col in range(SIZE)] for row in range(SIZE)]
        counts = rules.count_discs(board)
        if not (isinstance(counts, dict) and all(isinstance(counts.get(player), int) for player in PLAYERS)):
            raise TypeError(f"count_discs returned {counts!r} instead of a dict such as {{'yellow': 2, 'purple': 2}}")
        self.counts = {player: counts[player] for player in PLAYERS}
        self.is_over = state.turn is None
        self.is_computers_turn = state.players == 1 and state.turn == "purple"
        #: Whose disc a click places now, or None while clicks do nothing.
        self.human_turn = None if self.is_over or self.is_computers_turn else state.turn
        self.moves: list[Cell] = []
        if self.human_turn is not None:
            moves = play.as_cells(rules.legal_moves(board, self.human_turn), "legal_moves")
            self.moves = [move for move in moves if play.is_on_board(move)]


def _piece(rules: ModuleType, board, cell: Cell):
    piece = rules.piece_at(board, cell)
    return piece if piece in PLAYERS else None


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        players, level = saved.load_options()
        self.state = play.start_game(players, level)
        self._view: View | None = None
        self._view_of: GameState | None = None
        self._preview: list[Cell] = []
        self._preview_of: tuple | None = None
        #: The square picked with the keyboard, or None while the mouse is used.
        self.cursor: Cell | None = None
        self.hovered: Cell | None = None
        #: The state the computer is thinking about, the cell it picked, and for how long.
        self.plan_for: GameState | None = None
        self.plan: Cell | None = None
        self.thinking = 0.0
        #: The state in which the computer found no move to play, if any.
        self.stuck_on: GameState | None = None
        # Animations: how long ago the latest move was made, and the fades.
        self.seen_move = None
        self.move_age = 1.0
        self.ghost_fade: dict[Cell, float] = {}
        self.mark_ages: dict[Cell, float] = {}
        self.last_fade = [[0.0] * SIZE for _ in range(SIZE)]
        self.turn_fade = {player: 1.0 if player == self.state.turn else 0.0 for player in PLAYERS}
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
        self.state = play.choose_players(self.state, players)
        saved.save_options(self.state.players, self.state.level)

    def choose_level(self, level: str) -> None:
        self.state = play.choose_level(self.state, level)
        saved.save_options(self.state.players, self.state.level)

    def new_game(self) -> None:
        self.state = play.new_game(self.state)

    def place(self, cell: Cell) -> None:
        self.state = play.place(self.rules, self.state, cell)

    def try_place(self, cell: Cell) -> None:
        if self.view().human_turn is not None:
            self.place(cell)

    # What the board says

    @property
    def board(self):
        return self.state.board

    def view(self) -> View:
        if self._view_of is not self.state:
            self._view = View(self.rules, self.state)
            self._view_of = self.state
        return self._view

    def target(self) -> Cell | None:
        """The square under the keyboard cursor, or else under the mouse."""
        return self.cursor if self.cursor is not None else self.hovered

    def preview(self) -> list[Cell]:
        """The discs that a move on the target would flip."""
        view = self.view()
        target = self.target()
        key = (id(self.state), target)
        if self._preview_of != key:
            self._preview_of = key
            turn = view.human_turn
            self._preview = play.flips(self.rules, self.board, target, turn) if turn is not None and target in view.moves else []
        return self._preview

    def winner(self) -> str | None:
        counts = self.view().counts
        if counts["yellow"] > counts["purple"]:
            return "yellow"
        if counts["purple"] > counts["yellow"]:
            return "purple"
        return None

    def result_shows(self) -> bool:
        return self.view().is_over and self.over_for > RESULT_DELAY

    def name_of(self, player: str) -> str:
        """"You" and "The computer" with 1 player, the colors with 2."""
        if self.state.players == 2:
            return COLOR_NAMES[player]
        return "You" if player == "yellow" else "The computer"

    def title(self) -> str:
        won = self.winner()
        if won is None:
            return "It’s a draw"
        if self.state.players == 2:
            return f"{COLOR_NAMES[won]} wins!"
        return "You win!" if won == "yellow" else "The computer wins"

    def how(self) -> str:
        counts = self.view().counts
        return "The board is full." if counts["yellow"] + counts["purple"] == SIZE * SIZE else "Neither player can move."

    def describe_turn(self) -> str:
        view = self.view()
        counts = view.counts
        players = self.state.players
        turn = self.state.turn
        if view.is_over:
            title = self.title()
            score = f"{counts['yellow']} to {counts['purple']}"
            return f"{title}{'' if title.endswith('!') else '.'} {score}. {self.how()}"
        parts = []
        last = self.state.last_move
        if last is not None:
            parts.append(f"{self.name_of(last.player)} flipped {count(len(last.flipped), 'disc')}.")
        passed = self.state.passed
        if passed is not None:
            if players == 1 and passed == "yellow":
                parts.append("You have no move and pass.")
            else:
                parts.append(f"{self.name_of(passed)} has no move and passes.")
        if view.is_computers_turn:
            if self.stuck_on is not self.state:
                parts.append("The computer is thinking…")
            elif not play.as_cells(self.rules.legal_moves(self.board, "purple"), "legal_moves"):
                parts.append("The computer has no move.")
            else:
                parts.append("The computer can’t decide where to play.")
        elif not view.moves:
            parts.append("You have no move." if players == 1 else f"{self.name_of(turn)} has no move.")
        elif last is None:
            if players == 1:
                parts.append("You play yellow and go first. The dots show where you can play.")
            else:
                parts.append("Yellow goes first. The dots show where you can play.")
        else:
            again = " again" if passed else ""
            parts.append(f"Your turn{again}." if players == 1 else f"{self.name_of(turn)}’s turn{again}.")
        return " ".join(parts)

    def describe_cursor(self) -> str:
        cursor = self.cursor
        if cursor is None:
            return ""
        view = self.view()
        where = f"Row {cursor.row + 1}, column {cursor.col + 1}"
        piece = view.pieces[cursor.row][cursor.col]
        if piece is not None:
            return f"{where}: {piece} disc. "
        if view.human_turn is None:
            return f"{where}: empty. "
        if cursor not in view.moves:
            return f"{where}: no move. "
        return f"{where}: flips {count(len(self.preview()), 'disc')}. "

    def readout(self) -> str:
        return self.describe_cursor() + self.describe_turn()

    # Input

    def square_rect(self, cell: Cell) -> pygame.Rect:
        size = (self.board_rect.width - (SIZE - 1) * GAP) / SIZE
        x = self.board_rect.x + cell.col * (size + GAP)
        y = self.board_rect.y + cell.row * (size + GAP)
        return pygame.Rect(round(x), round(y), round(x + size) - round(x), round(y + size) - round(y))

    def square_at(self, pos) -> Cell | None:
        if not self.board_rect.collidepoint(pos):
            return None
        for row in range(SIZE):
            for col in range(SIZE):
                if self.square_rect(Cell(col, row)).collidepoint(pos):
                    return Cell(col, row)
        return None

    def start_cursor(self) -> Cell:
        moves = self.view().moves
        return moves[0] if moves else MIDDLE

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
            self.hovered = self.square_at(event.pos)
            if self.board_rect.inflate(20, 20).collidepoint(event.pos):
                self.cursor = None
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            cell = self.square_at(event.pos)
            if cell is not None:
                self.try_place(cell)
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.key in ARROWS:
            if self.cursor is None:
                self.cursor = self.start_cursor()
            else:
                step = play.as_cell(self.rules.next_cell(self.cursor, ARROWS[event.key]))
                if step is not None and play.is_on_board(step):
                    self.cursor = step
        elif event.key in ENTER:
            if self.result_shows():
                self.new_game()
            elif self.cursor is None:
                self.cursor = self.start_cursor()
            else:
                self.try_place(self.cursor)

    # Time

    def update(self, seconds: float) -> None:
        view = self.view()
        last = self.state.last_move
        if last is not self.seen_move:
            self.seen_move = last
            self.move_age = 0.0
        else:
            self.move_age += seconds

        for row in range(SIZE):
            for col in range(SIZE):
                is_last = last is not None and last.cell == (col, row) and view.pieces[row][col] == last.player
                self.last_fade[row][col] = approach(self.last_fade[row][col], 1.0 if is_last else 0.0, seconds / 0.16)

        target = self.target()
        self.ghost_fade = {
            move: approach(self.ghost_fade.get(move, 0.0), 1.0 if move == target else 0.0, seconds / 0.14) for move in view.moves
        }
        self.mark_ages = {cell: self.mark_ages.get(cell, -seconds) + seconds for cell in self.preview()}
        for player in PLAYERS:
            self.turn_fade[player] = approach(self.turn_fade[player], 1.0 if self.state.turn == player else 0.0, seconds / 0.16)
        self.over_for = self.over_for + seconds if view.is_over else 0.0

        self.think(seconds)

    def think(self, seconds: float) -> None:
        """The computer works out its move at once, so that an error in a step
        shows straight away, and plays it a moment later."""
        if not self.view().is_computers_turn:
            self.plan_for = None
            return
        if self.plan_for is not self.state:
            self.plan_for = self.state
            self.plan = play.computer_move(self.rules, self.board, "purple", self.state.level)
            self.thinking = 0.0
        self.thinking += seconds
        if self.thinking < COMPUTER_DELAY or self.stuck_on is self.state:
            return
        move = play.as_cell(self.plan)
        if move is not None and play.is_on_board(move) and play.is_legal(self.rules, self.board, move, "purple"):
            before = self.state
            self.place(move)
            if self.state is not before:
                return
        self.stuck_on = self.state

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        view = self.view()
        # The board gets whatever room the header, two lines of readout and the controls leave.
        below = 10 + 22 + 44 + 8 + 40 + 12 + 40
        size = max(200, min(520, rect.width - 20, rect.bottom - (rect.y + 66 + 14 + 10) - below))
        column = pygame.Rect(0, rect.y, size + 20, rect.height)
        column.centerx = rect.centerx
        top = ui.header(surface, column, "Reversi", []) + 14
        self.draw_stats(surface, column, view)
        self.board_rect = pygame.Rect(column.x + 10, top + 10, size, size)
        ui.board_frame(surface, self.board_rect)
        if self.cursor is not None:
            pygame.draw.rect(surface, theme.ACCENT, self.board_rect.inflate(32, 32), width=3, border_radius=19)
        self.draw_squares(surface, view)

        readout = ui.text(surface, self.readout(), 16, theme.MUTED, (column.x, self.board_rect.bottom + 22), wrap=column.width)
        self.draw_controls(surface, column, max(self.board_rect.bottom + 52, readout.bottom + 8))

        if self.result_shows():
            counts = view.counts
            picture = score_picture(counts["yellow"], counts["purple"])
            ui.result_panel(surface, self.board_rect, self.title(), [self.how()], None, None, self.again_button, picture=picture)

    def draw_stats(self, surface: pygame.Surface, column: pygame.Rect, view: View) -> None:
        """The disc counts on the right of the title, each with a disc beside
        its name, and a line under the one whose turn it is. (ui.Stat has
        icons and the line too, but these are wider, with bigger discs.)"""
        x = column.right
        for player in reversed(PLAYERS):
            label = "Computer" if self.state.players == 1 and player == "purple" else self.name_of(player)
            value = str(view.counts[player])
            width = max(88, 26 + ui.text_size(label, 14)[0], ui.text_size(value, 24, bold=True)[0])
            x -= width
            box = pygame.Rect(x, column.y + 9, 20, 20)
            surface.blit(badge_image(player, 20, 6, 16), box)
            ui.text(surface, label, 14, theme.MUTED, (box.right + 6, box.centery), "midleft")
            ui.text(surface, value, 24, theme.TEXT, (x, column.y + 30), bold=True)
            fade = self.turn_fade[player]
            if fade > 0:
                pygame.draw.rect(surface, mix(theme.PAGE, theme.ACCENT, fade), (x, column.y + 63, width, 3))
            x -= 24

    def draw_squares(self, surface: pygame.Surface, view: View) -> None:
        last = self.state.last_move
        turn = view.human_turn
        moves = set(view.moves)
        preview = set(self.preview())
        for row in range(SIZE):
            for col in range(SIZE):
                cell = Cell(col, row)
                rect = self.square_rect(cell)
                piece = view.pieces[row][col]
                radius = round(rect.width * 0.12)
                pygame.draw.rect(surface, mix(SQUARE, SQUARE_LAST, self.last_fade[row][col]), rect, border_radius=radius)
                size = rect.width * 0.84
                if piece is not None:
                    self.draw_piece(surface, piece, cell, rect.center, size)
                elif turn is not None and cell in moves:
                    # Where you can play: a small disc of yours, which grows under the mouse or the cursor.
                    grow = ease_out(self.ghost_fade.get(cell, 0.0))
                    blit_disc(surface, turn, rect.center, rect.width * (0.30 + 0.54 * grow), alpha=0.6 - 0.1 * grow)
                if piece is not None and turn is not None and cell in preview:
                    # On the discs that would flip: a small disc of the one who plays.
                    shown = ease_out(self.mark_ages.get(cell, 1.0) / 0.14)
                    blit_disc(surface, turn, rect.center, rect.width * 0.34 * (0.5 + 0.5 * shown), "mark", alpha=shown)
                if cell == self.cursor:
                    pygame.draw.rect(surface, theme.WHITE, rect.inflate(4, 4), width=3, border_radius=radius + 2)

    def draw_piece(self, surface: pygame.Surface, piece: str, cell: Cell, center, size: float) -> None:
        """A disc, growing into place if it's new, or flipping if it just flipped:
        the old disc narrows to an edge, and the new one widens again. Discs
        further away from the new one flip a little later."""
        last = self.state.last_move
        if last is not None and piece == last.player:
            if cell == last.cell:
                grow = PLACE_EASE(self.move_age / PLACE_TIME)
                blit_disc(surface, piece, center, size * (0.4 + 0.6 * grow), alpha=min(1.0, grow))
                return
            if cell in last.flipped:
                age = self.move_age - (distance(last.cell, cell) - 1) * FLIP_STAGGER
                if age < FLIP_TIME:
                    blit_disc(surface, play.other_player(piece), center, size, scale_x=1 - ease_in(age / FLIP_TIME))
                else:
                    blit_disc(surface, piece, center, size, scale_x=ease_out((age - FLIP_TIME) / FLIP_TIME))
                return
        blit_disc(surface, piece, center, size)

    def draw_controls(self, surface: pygame.Surface, column: pygame.Rect, y: int) -> None:
        ui.choice_row(surface, "Players", self.player_buttons, column.x, y, selected=self.state.players - 1)
        level = LEVELS.index(self.state.level)
        ui.choice_row(surface, "Level", self.level_buttons, column.right, y, selected=level, enabled=self.state.players == 1, align="right")

        ui.layout_row([self.new_button], column.right, y + 52, align="right")
        self.new_button.draw(surface)


def score_picture(yellow: int, purple: int) -> ui.Picture:
    """The score in the result panel, between a disc of each player."""
    score = f"{yellow} – {purple}"
    width, height = ui.text_size(score, 34, bold=True)

    def draw(surface: pygame.Surface, rect: pygame.Rect) -> None:
        score_rect = ui.text(surface, score, 34, theme.TEXT, (rect.centerx, rect.y), "midtop", bold=True)
        for player, x in (("yellow", score_rect.left - 12 - 16), ("purple", score_rect.right + 12 + 16)):
            box = pygame.Rect(0, 0, 32, 32)
            box.center = (x, score_rect.centery)
            surface.blit(badge_image(player, 32, 8, 26), box)

    return ui.Picture(width + 2 * (32 + 12), height, draw)
