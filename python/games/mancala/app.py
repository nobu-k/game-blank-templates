"""Mancala on the screen: the board, the sowing, the choices and the computer.
Every rule comes from self.rules, so this runs on a learner's functions too."""

from __future__ import annotations

import math
from types import ModuleType
from typing import NamedTuple

import pygame

from games.mancala import layout, saved
from games.mancala import state as play
from games.mancala.describe import pit_number, player_name, stone_count
from games.mancala.model import LEVELS, PLAYERS, Board, Frame
from games.mancala.shapes import COLORS, PALE, badge_icon, blit_badge, draw_symbol
from games.shared import theme, ui
from games.shared.app import GameApp
from games.shared.theme import approach, ease_in_out, ease_out, mix

#: How long the computer seems to think, in seconds.
COMPUTER_DELAY = 0.6
LEVEL_NAMES = {"easy": "Easy", "medium": "Medium"}
ENTER = (pygame.K_RETURN, pygame.K_KP_ENTER, pygame.K_SPACE)
#: The board is drawn this many times bigger, then scaled down, for smooth edges.
SMOOTH = 2
#: The most the board is scaled up from its 800 x 284 units.
MOST_WIDTH = 880
#: Room for two lines of text under the board.
READOUT_HEIGHT = 46

BLACK = (0, 0, 0)
TRAY = mix(theme.BOARD, theme.WHITE, 0.035)
TRAY_TURN = mix(theme.BOARD, theme.WHITE, 0.065)
#: Pale pebbles, in four shades that aren't either player's color.
SHADES = [PALE, mix(PALE, theme.BLUE, 0.3), mix(PALE, theme.YELLOW, 0.34), mix(PALE, theme.RED, 0.28)]


class Preview(NamedTuple):
    """What sowing the pit under the cursor would do."""

    path: list[int]
    #: Where the last stone lands, as the path shows.
    last: int | None
    #: The last stone lands in the player's store.
    again: bool
    #: The pit across whose stones the move takes, if it captures.
    target: int | None
    #: How many stones the capture takes, the last one included.
    taken: int


class View(NamedTuple):
    """What the rules say about the board now."""

    #: The picture of a move being shown, if one is.
    shown: Frame | None
    board: Board
    over: bool
    #: Whose tray is lit: the player to move, or the one whose move is shown.
    mover: str | None
    is_computers_turn: bool
    #: The player who picks a pit now, or None while nobody can.
    human_turn: str | None
    #: The player's own pits, left to right, the way the arrow keys go.
    order: list[int]
    playable: list[int]
    #: The pit under the cursor, if it is one of the player's own.
    active: int | None
    preview: Preview | None


def path_from(rules: ModuleType, board: Board, pit: int, player: str) -> list[int]:
    """The pits and stores that the stones in pit go to, one per stone, as
    next_pit says. It stops where next_pit goes nowhere."""
    path = []
    at = pit
    for _ in range(min(play.stones_in(board, pit), 48)):
        after = rules.next_pit(at, player)
        if not play.is_spot(after) or after == at:
            break
        path.append(after)
        at = after
    return path


def preview_of(rules: ModuleType, board: Board, pit: int, player: str) -> Preview:
    path = path_from(rules, board, pit, player)
    after, last = play.sowing(rules, board, pit, player)
    across = None
    if play.is_spot(last) and last in play.own_pits(rules, player) and play.stones_in(after, last) == 1:
        across = rules.opposite_pit(last)
    target = across if play.is_spot(across) and across in play.own_pits(rules, play.other_player(player)) else None
    return Preview(
        path=path,
        last=path[-1] if path else None,
        again=bool(rules.is_extra_turn(last, player)),
        target=target,
        taken=0 if target is None else 1 + play.stones_in(after, target),
    )


def count_text(value) -> str:
    """A count to show: a whole number, or ? if a step put something else there."""
    return str(value) if isinstance(value, int) and not isinstance(value, bool) and value >= 0 else "?"


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        players, level = saved.load_options()
        self.match = play.start_match(players, level)
        #: The pit the cursor is on, and whether the mouse or the keyboard put it there.
        self.cursor: tuple[int, str] | None = None
        #: How long the current picture of a move has shown.
        self.frame_time = 0.0
        #: The game the computer is thinking about, the pit it picked, and for how long.
        self.plan_for = None
        self.plan = None
        self.thinking = 0.0
        #: The game in which the computer found no pit to sow, if any.
        self.stuck_on = None
        # Animations.
        self.clock = 0.0
        self.tray_fade = {player: 0.0 for player in PLAYERS}
        self.turn_fade = {player: 0.0 for player in PLAYERS}
        self.seen_counts = [0] * 14
        #: For each pit and store, the stones that just dropped in, and how long ago.
        self.stone_ages: list[dict[int, float]] = [{} for _ in range(14)]
        self.taken_frame: Frame | None = None
        self.taken_age = 1.0
        self.hand_from: tuple[float, float] | None = None
        self.hand_to: tuple[float, float] | None = None
        self.hand_age = 1.0
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.scale = 1.0
        self.canvas: pygame.Surface | None = None
        self.player_buttons = [ui.Choice(str(count), lambda count=count: self.choose_players(count)) for count in (1, 2)]
        self.level_buttons = [ui.Choice(LEVEL_NAMES[level], lambda level=level: self.choose_level(level)) for level in LEVELS]
        self.new_button = ui.Button("New game", self.new_game)
        self.again_button = ui.Button("Play again", self.new_game, primary=True)

    # Actions

    def choose_players(self, players: int) -> None:
        self.match = play.choose_players(self.match, players)
        saved.save_options(self.match.players, self.match.level)

    def choose_level(self, level: str) -> None:
        self.match = play.choose_level(self.match, level)
        saved.save_options(self.match.players, self.match.level)

    def new_game(self) -> None:
        self.match = play.new_match(self.match)

    def sow(self, pit: int) -> None:
        self.match = play.sow_pit(self.rules, self.match, pit)

    # What the board says

    def view(self) -> View:
        match = self.match
        game = match.game
        shown = match.frames[match.frame] if play.is_showing(match) else None
        board = shown.board if shown else game.board
        over = play.is_over(self.rules, game.board)
        mover = match.last_move.player if shown and match.last_move else None if over else game.turn
        is_computers_turn = match.players == 1 and not over and not shown and game.turn == "purple"
        human_turn = None if over or shown or is_computers_turn else game.turn

        mine = play.own_pits(self.rules, human_turn) if human_turn else []
        order = sorted({pit for pit in mine if not layout.is_store(pit)}, key=layout.column_of)
        playable = [pit for pit in order if play.stones_in(board, pit) > 0]
        active = self.cursor[0] if self.cursor and self.cursor[0] in order else None
        preview = None
        if active is not None and human_turn and active in playable:
            preview = preview_of(self.rules, board, active, human_turn)
        return View(shown, board, over, mover, is_computers_turn, human_turn, order, playable, active, preview)

    def score_of(self, board: Board, player: str) -> int:
        """The stones in a player's store, as store_of finds it."""
        store = self.rules.store_of(player)
        return play.stones_in(board, store) if play.is_spot(store) else 0

    def name_of(self, player: str) -> str:
        """"You" and "The computer" with 1 player, "Green" and "Purple" with 2."""
        if self.match.players == 2:
            return player_name(player)
        return "You" if player == "green" else "The computer"

    def winner(self, view: View):
        return self.rules.winner(list(self.match.game.board)) if view.over else None

    def title(self, view: View) -> str:
        won = self.winner(view)
        if won not in PLAYERS:
            return "It’s a draw"
        if self.match.players == 2:
            return f"{player_name(won)} wins!"
        return "You win!" if won == "green" else "The computer wins"

    def result_shows(self, view: View) -> bool:
        return view.over and not view.shown

    def describe_shown(self, view: View) -> str:
        move = self.match.last_move
        if not view.shown or not move:
            return ""
        who = self.name_of(move.player)
        if view.shown.kind == "capture":
            return f"{who} captured {stone_count(move.captured)}!"
        if view.shown.kind == "sweep":
            return "One side is empty: the stones left go to their owner’s store."
        sows = "sow" if who == "You" else "sows"
        return f"{who} {sows} {stone_count(move.stones)} from pit {pit_number(move.pit)}…"

    def describe_turn(self, view: View) -> str:
        if view.shown:
            return self.describe_shown(view)
        game = self.match.game
        players = self.match.players
        if view.over:
            title = self.title(view)
            end = "" if title.endswith("!") else "."
            return f"{title}{end} {self.score_of(game.board, 'green')} to {self.score_of(game.board, 'purple')}."
        parts = []
        last_move = self.match.last_move
        if last_move:
            who = self.name_of(last_move.player)
            if last_move.captured > 0:
                parts.append(f"{who} captured {stone_count(last_move.captured)}.")
            if last_move.again and last_move.player == game.turn:
                if players == 2:
                    parts.append(f"The last stone landed in {who}’s store: {who} goes again.")
                elif last_move.player == "green":
                    parts.append("Your last stone landed in your store: go again.")
                else:
                    parts.append("Its last stone landed in its store: the computer goes again.")
        turn_name = self.name_of(game.turn)
        if view.is_computers_turn:
            if self.stuck_on is game:
                if not play.playable_pits(self.rules, game.board, "purple"):
                    parts.append("The computer has no pit it can sow.")
                else:
                    parts.append("The computer can’t decide which pit to sow.")
            elif not (last_move and last_move.again):
                parts.append("The computer is thinking…")
            return " ".join(parts)
        if not play.playable_pits(self.rules, game.board, game.turn):
            parts.append("You have no pit you can sow." if players == 1 else f"{turn_name} has no pit they can sow.")
        elif not last_move:
            parts.append("You begin: pick a pit on your side, the bottom row." if players == 1 else "Green begins: pick a pit on the bottom row.")
        elif not last_move.again:
            parts.append("Your turn." if players == 1 else f"{turn_name}’s turn.")
        return " ".join(parts)

    def focused(self, view: View) -> str:
        """The pit the keyboard is on, for the line under the board."""
        if view.active is None or not self.cursor or self.cursor[1] == "mouse":
            return ""
        stones = play.stones_in(view.board, view.active)
        text = f"Pit {pit_number(view.active)}: "
        if stones == 0:
            return text + "empty. "
        text += stone_count(stones)
        if view.preview and view.preview.again:
            text += ", ending in your store: another turn"
        if view.preview and view.preview.target is not None:
            text += f", ending in an empty pit: you take {view.preview.taken}"
        return text + ". "

    def readout(self) -> str:
        view = self.view()
        return self.focused(view) + self.describe_turn(view)

    # Input

    def pit_at(self, pos) -> int | None:
        if self.scale <= 0:
            return None
        x = (pos[0] - self.board_rect.x) / self.scale
        y = (pos[1] - self.board_rect.y) / self.scale
        return layout.pit_at(x, y)

    def try_sow(self, view: View, pit: int) -> None:
        if pit in view.playable:
            self.sow(pit)

    def handle_event(self, event: pygame.event.Event) -> None:
        view = self.view()
        buttons = [*self.player_buttons, self.new_button]
        if self.match.players == 1:
            buttons += self.level_buttons
        if self.result_shows(view):
            buttons.append(self.again_button)
        if event.type == pygame.MOUSEBUTTONDOWN and not self.board_rect.inflate(20, 20).collidepoint(event.pos):
            if self.cursor and self.cursor[1] == "keyboard":
                self.cursor = None
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.MOUSEMOTION:
            pit = self.pit_at(event.pos)
            if pit is None:
                if self.cursor and self.cursor[1] == "mouse":
                    self.cursor = None
            else:
                self.cursor = (pit, "mouse")
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            pit = self.pit_at(event.pos)
            if pit is not None:
                self.try_sow(view, pit)
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event, view)

    def handle_key(self, event: pygame.event.Event, view: View) -> None:
        order, playable, active = view.order, view.playable, view.active
        at = order.index(active) if active is not None else -1
        first = playable[0] if playable else order[0] if order else None
        key = event.key
        if key == pygame.K_LEFT:
            pit = first if at == -1 else order[max(at - 1, 0)]
        elif key == pygame.K_RIGHT:
            pit = first if at == -1 else order[min(at + 1, len(order) - 1)]
        elif key == pygame.K_HOME:
            pit = order[0] if order else None
        elif key == pygame.K_END:
            pit = order[-1] if order else None
        elif key in ENTER:
            if self.result_shows(view):
                self.new_game()
                return
            if active is not None:
                self.try_sow(view, active)
            pit = active if active is not None else first
        elif key == pygame.K_n:
            self.new_game()
            return
        else:
            return
        if pit is not None:
            self.cursor = (pit, "keyboard")

    # Time

    def update(self, seconds: float) -> None:
        self.clock += seconds
        if play.is_showing(self.match):
            self.frame_time += seconds
            stones = self.match.last_move.stones if self.match.last_move else 1
            duration = play.frame_duration(self.match.frames[self.match.frame], stones)
            if self.frame_time >= duration:
                self.frame_time = min(self.frame_time - duration, duration)
                self.match = play.tick(self.match)
        else:
            self.frame_time = 0.0
        view = self.view()

        for player in PLAYERS:
            self.tray_fade[player] = approach(self.tray_fade[player], 1.0 if view.mover == player else 0.0, seconds / 0.2)
            self.turn_fade[player] = approach(self.turn_fade[player], 1.0 if view.mover == player else 0.0, seconds / 0.16)

        # Stones that just dropped in grow into place.
        for index in range(14):
            count = min(play.stones_in(view.board, index), 96)
            ages = self.stone_ages[index]
            for stone in range(self.seen_counts[index], count):
                ages[stone] = 0.0
            self.stone_ages[index] = {stone: age + seconds for stone, age in ages.items() if stone < count and age + seconds < 0.24}
            self.seen_counts[index] = count

        # Pits that a capture or a sweep empties flash.
        shown = view.shown
        if shown and shown.kind in ("capture", "sweep") and shown is not self.taken_frame:
            self.taken_frame = shown
            self.taken_age = 0.0
        self.taken_age += seconds

        # The hand glides from pit to pit.
        hand = self.hand_index(view)
        if hand is None:
            self.hand_from = self.hand_to = None
        else:
            target = layout.hand_of(hand)
            if self.hand_to is None:
                self.hand_from = self.hand_to = target
                self.hand_age = 1.0
            elif target != self.hand_to:
                self.hand_from = self.hand_position()
                self.hand_to = target
                self.hand_age = 0.0
            self.hand_age += seconds

        self.think(seconds, view)

    def think(self, seconds: float, view: View) -> None:
        """The computer works out its pit at once, so that an error in a step
        shows straight away, and sows it a moment later."""
        game = self.match.game
        if not view.is_computers_turn:
            self.plan_for = None
            return
        if self.plan_for is not game:
            self.plan_for = game
            self.plan = play.computer_move(self.rules, game.board, "purple", self.match.level)
            self.thinking = 0.0
        self.thinking += seconds
        if self.thinking < COMPUTER_DELAY or self.stuck_on is game:
            return
        if play.can_sow(self.rules, game, self.plan):
            self.sow(self.plan)
        else:
            self.stuck_on = game

    @staticmethod
    def hand_index(view: View) -> int | None:
        shown = view.shown
        if shown and shown.kind in ("pick", "drop") and play.is_spot(shown.hand):
            return shown.hand
        return None

    def hand_position(self) -> tuple[float, float]:
        (x1, y1), (x2, y2) = self.hand_from, self.hand_to
        t = ease_out(self.hand_age / 0.15)
        return x1 + (x2 - x1) * t, y1 + (y2 - y1) * t

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        view = self.view()
        below = 12 + READOUT_HEIGHT + 8 + 40
        room = rect.height - (66 + 14 + 20) - below
        self.scale = max(0.4, min(min(rect.width - 20, MOST_WIDTH) / layout.WIDTH, room / layout.HEIGHT))
        width, height = round(layout.WIDTH * self.scale), round(layout.HEIGHT * self.scale)
        column = pygame.Rect(0, rect.y, width + 20, rect.height)
        column.centerx = rect.centerx

        stats = [
            ui.Stat(
                ("You" if player == "green" else "Computer") if self.match.players == 1 else player_name(player),
                str(self.score_of(view.board, player)),
                icon=badge_icon(player),
                active=self.turn_fade[player],
            )
            for player in PLAYERS
        ]
        top = ui.header(surface, column, "Mancala", stats) + 14
        self.board_rect = pygame.Rect(column.x + 10, top + 10, width, height)
        ui.board_frame(surface, self.board_rect)
        if self.cursor and self.cursor[1] == "keyboard" and view.active is not None:
            pygame.draw.rect(surface, theme.ACCENT, self.board_rect.inflate(32, 32), width=3, border_radius=19)
        self.draw_board(surface, view)

        y = self.board_rect.bottom + 22
        ui.text(surface, self.focused(view) + self.describe_turn(view), 16, theme.MUTED, (column.x, y), wrap=column.width)
        self.draw_controls(surface, column, y + READOUT_HEIGHT + 8)

        if self.result_shows(view):
            game = self.match.game
            picture = score_picture(self.score_of(game.board, "green"), self.score_of(game.board, "purple"))
            ui.result_panel(surface, self.board_rect, self.title(view), ["The bigger store wins."], None, None, self.again_button, picture=picture)

    def draw_controls(self, surface: pygame.Surface, column: pygame.Rect, y: int) -> None:
        edge = ui.choice_row(surface, "Players", self.player_buttons, column.x, y, selected=self.match.players - 1)
        level = LEVELS.index(self.match.level)
        ui.choice_row(surface, "Level", self.level_buttons, edge + 20, y, selected=level, enabled=self.match.players == 1)
        ui.layout_row([self.new_button], column.right, y, align="right")
        self.new_button.draw(surface)

    def draw_board(self, surface: pygame.Surface, view: View) -> None:
        """The trays, pits, stores, stones and rings, drawn big and scaled down,
        then the numbers and the hand on top."""
        size = (self.board_rect.width * SMOOTH, self.board_rect.height * SMOOTH)
        if self.canvas is None or self.canvas.get_size() != size:
            self.canvas = pygame.Surface(size)
        big = self.canvas
        big.fill(theme.BOARD)
        k = size[0] / layout.WIDTH
        board = view.board
        shown = view.shown
        last_move = self.match.last_move
        show_last = shown is None and view.preview is None and last_move is not None

        for player in PLAYERS:
            fade = self.tray_fade[player]
            top = layout.TRAY_TOP if player == "purple" else layout.TRAY_BOTTOM - layout.TRAY_HEIGHT
            box = (layout.TRAY_LEFT * k, top * k, layout.TRAY_WIDTH * k, layout.TRAY_HEIGHT * k)
            stroked_stadium(big, box, mix(TRAY, TRAY_TURN, fade), mix(theme.BOARD, COLORS[player][0], 0.3 + 0.7 * fade), 2.5 * k)

        owners = {index: play.store_owner(self.rules, index) for index in (6, 13)}
        for index in range(14):
            self.draw_spot(big, k, view, index, owners.get(index), show_last)

        turn = view.human_turn
        preview = view.preview
        if preview and turn:
            color = COLORS[turn][0]
            phase = self.clock / 1.2 % 2
            pulse = 0.14 + 0.28 * ease_in_out(phase if phase <= 1 else 2 - phase)
            for index in [preview.target, preview.last if preview.again else None]:
                if index is not None and play.is_spot(index):
                    path = ring_path(index, k)
                    translucent(big, ring_bounds(index, k, 8), pulse, lambda layer, offset: fill_path(layer, color, path, offset))
                    dashed(big, color, path, 4 * k, 9 * k, 7 * k)
            for index in dict.fromkeys(preview.path):
                path = ring_path(index, k)
                if index == preview.last:
                    stroke_path(big, color, path, 5 * k)
                else:
                    translucent(big, ring_bounds(index, k, 8), 0.55, lambda layer, offset: dashed(layer, theme.WHITE, path, 3 * k, 6 * k, 7 * k, offset))
        if view.active is not None:
            path = ring_path(view.active, k)
            translucent(big, ring_bounds(view.active, k, 12), 0.3, lambda layer, offset: stroke_path(layer, theme.WHITE, path, 10 * k, offset))
        if show_last and play.is_spot(last_move.last) and not layout.is_store(last_move.last):
            path = ring_path(last_move.last, k)
            translucent(big, ring_bounds(last_move.last, k, 8), 0.4, lambda layer, offset: dashed(layer, theme.WHITE, path, 2.5 * k, 3 * k, 6 * k, offset))

        for index, owner in owners.items():
            if owner:
                x, y = layout.label_of(index)
                draw_symbol(big, owner, COLORS[owner][0], ((x - 18) * k, y * k), 22 * k)

        surface.blit(pygame.transform.smoothscale(big, self.board_rect.size), self.board_rect)
        self.draw_numbers(surface, view, owners)
        self.draw_hand(surface)

    def draw_spot(self, big: pygame.Surface, k: float, view: View, index: int, owner: str | None, show_last: bool) -> None:
        """A pit or store, and the stones in it."""
        board = view.board
        shown = view.shown
        last_move = self.match.last_move
        cx, cy = layout.center_of(index)
        store = layout.is_store(index)
        background = theme.BOARD if store else mix(TRAY, TRAY_TURN, self.tray_fade["green" if index < 6 else "purple"])
        fill = mix(background, BLACK, 0.34)
        if shown and shown.kind == "drop" and shown.hand == index:
            fill = mix(background, theme.WHITE, 0.14)
        if shown and index in shown.taken:
            fill = mix(mix(background, theme.WHITE, 0.4), fill, ease_out(self.taken_age / 0.7))
        width = 3 if store else 2
        edge = mix(fill, theme.WHITE, 0.14 if store else 0.28 if index in view.playable else 0.07)
        if owner:
            edge = COLORS[owner][0]
        dashed_from = show_last and last_move.pit == index
        if dashed_from:
            width = 3
            edge = COLORS[last_move.player][0]
        if store:
            box = ((cx - layout.STORE_WIDTH / 2) * k, layout.TRAY_TOP * k, layout.STORE_WIDTH * k, (layout.TRAY_BOTTOM - layout.TRAY_TOP) * k)
            stroked_stadium(big, box, fill, edge, 0 if dashed_from else width * k)
            outline = stadium_path(box)
        else:
            r = layout.PIT_RADIUS * k
            if not dashed_from:
                pygame.draw.circle(big, edge, (cx * k, cy * k), r + width * k / 2)
            pygame.draw.circle(big, fill, (cx * k, cy * k), r - (0 if dashed_from else width * k / 2))
            outline = circle_path(cx * k, cy * k, r)
        if dashed_from:
            dashed(big, edge, outline, width * k, 7 * k, 6 * k)

        ages = self.stone_ages[index]
        for number, stone in enumerate(layout.stones_of(min(play.stones_in(board, index), 96), index)):
            center = ((cx + stone.x) * k, (cy + stone.y) * k)
            age = ages.get(number)
            if age is None:
                draw_stone(big, center, stone.r * k, SHADES[stone.shade], k)
            else:
                grow = ease_out(age / 0.24)
                r = stone.r * k * (1.8 - 0.8 * grow)
                bounds = pygame.Rect(0, 0, 2 * r + 4 * k, 2 * r + 4 * k)
                bounds.center = (round(center[0]), round(center[1]))
                translucent(big, bounds, grow, lambda layer, offset: draw_stone(layer, (center[0] + offset[0], center[1] + offset[1]), r, SHADES[stone.shade], k))

    def draw_numbers(self, surface: pygame.Surface, view: View, owners: dict) -> None:
        """The stones in each pit and store, and how often a big pit's stones
        pass a pit."""
        scale = self.scale
        left, top = self.board_rect.topleft
        for index in range(14):
            x, y = layout.label_of(index)
            text = count_text(view.board[index] if index < len(view.board) else None)
            if owners.get(index):
                ui.text(surface, text, round(28 * scale), PALE, (left + (x + 12) * scale, top + y * scale), "center", bold=True)
            else:
                ui.text(surface, text, round(24 * scale), mix(theme.BOARD, PALE, 0.8), (left + x * scale, top + y * scale), "center", bold=True)
        if view.preview:
            counts: dict[int, int] = {}
            for index in view.preview.path:
                counts[index] = counts.get(index, 0) + 1
            for index, count in counts.items():
                if count >= 2:
                    x, y = layout.hand_of(index)
                    ui.text(surface, f"×{count}", round(20 * scale), PALE, (left + (x + 30) * scale, top + y * scale), "midleft", bold=True)

    def draw_hand(self, surface: pygame.Surface) -> None:
        """The stones still to sow, going from pit to pit."""
        view = self.view()
        move = self.match.last_move
        if self.hand_to is None or not view.shown or not move:
            return
        x, y = self.hand_position()
        center = (self.board_rect.x + x * self.scale, self.board_rect.y + y * self.scale)
        holding = view.shown.holding
        radius = (19 if holding > 0 else 9) * self.scale
        color = COLORS[move.player][0]
        pygame.draw.aacircle(surface, mix(color, BLACK, 0.35), center, radius + self.scale)
        pygame.draw.aacircle(surface, color, center, radius - self.scale)
        if holding > 0:
            ui.text(surface, str(holding), round(22 * self.scale), theme.BOARD, center, "center", bold=True)


def score_picture(green: int, purple: int) -> ui.Picture:
    """The score in the result panel, between the badges of the players."""
    score = f"{green} – {purple}"
    width, height = ui.text_size(score, 34, bold=True)

    def draw(surface: pygame.Surface, rect: pygame.Rect) -> None:
        score_rect = ui.text(surface, score, 34, theme.TEXT, (rect.centerx, rect.y), "midtop", bold=True)
        for player, x in (("green", score_rect.left - 10 - 14), ("purple", score_rect.right + 10 + 14)):
            blit_badge(surface, player, (x, score_rect.centery), 28)

    return ui.Picture(width + 2 * (28 + 10), height, draw)


# Shapes on the big board. A path is a closed outline, as points with the
# direction straight out from it: (x, y, out_x, out_y).


def stroked_stadium(surface: pygame.Surface, box, fill, edge, width: float) -> None:
    """A rounded box whose short sides are half circles, its edge width wide,
    half outside the box and half inside."""
    x, y, w, h = box
    if width > 0:
        outer = pygame.Rect(round(x - width / 2), round(y - width / 2), round(w + width), round(h + width))
        pygame.draw.rect(surface, edge, outer, border_radius=min(outer.width, outer.height) // 2)
    inner = pygame.Rect(round(x + width / 2), round(y + width / 2), round(w - width), round(h - width))
    pygame.draw.rect(surface, fill, inner, border_radius=min(inner.width, inner.height) // 2)


def stadium_path(box, step: float = 1.5) -> list[tuple[float, float, float, float]]:
    """The outline of a stadium: a half circle at each end, joined by straight sides."""
    x, y, w, h = box
    r = min(w, h) / 2
    if h >= w:
        arcs = [((x + r, y + r), -math.pi, 0.0), ((x + r, y + h - r), 0.0, math.pi)]
    else:
        arcs = [((x + w - r, y + r), -math.pi / 2, math.pi / 2), ((x + r, y + r), math.pi / 2, 3 * math.pi / 2)]
    points = []
    for (ex, ey), start, end in arcs:
        count = max(8, int(r * (end - start) / step))
        for number in range(count + 1):
            angle = start + (end - start) * number / count
            points.append((ex + math.cos(angle) * r, ey + math.sin(angle) * r, math.cos(angle), math.sin(angle)))
    points.append(points[0])
    return _fill_in(points, step)


def circle_path(cx: float, cy: float, r: float, step: float = 1.5) -> list[tuple[float, float, float, float]]:
    count = max(24, int(2 * math.pi * r / step))
    return [(cx + math.cos(a) * r, cy + math.sin(a) * r, math.cos(a), math.sin(a)) for a in (2 * math.pi * n / count for n in range(count + 1))]


def _fill_in(points, step: float):
    """The points of a path, with more along its straight parts."""
    filled = [points[0]]
    for (x1, y1, nx, ny), (x2, y2, mx, my) in zip(points, points[1:]):
        steps = max(1, int(math.hypot(x2 - x1, y2 - y1) / step))
        for number in range(1, steps + 1):
            t = number / steps
            same = (nx, ny) if t < 1 else (mx, my)
            filled.append((x1 + (x2 - x1) * t, y1 + (y2 - y1) * t, *same))
    return filled


def ring_bounds(index: int, k: float, margin: float) -> pygame.Rect:
    """The box around the ring of a pit or store, and margin more."""
    cx, cy = layout.center_of(index)
    if layout.is_store(index):
        w, h = layout.STORE_WIDTH + 12 + margin * 2, layout.TRAY_BOTTOM - layout.TRAY_TOP + 12 + margin * 2
    else:
        w = h = (layout.PIT_RADIUS + 7 + margin) * 2
    return pygame.Rect(math.floor((cx - w / 2) * k), math.floor((cy - h / 2) * k), math.ceil(w * k) + 2, math.ceil(h * k) + 2)


def ring_path(index: int, k: float):
    """The ring around a pit or store, a little outside it."""
    cx, cy = layout.center_of(index)
    if layout.is_store(index):
        w, h = layout.STORE_WIDTH + 12, layout.TRAY_BOTTOM - layout.TRAY_TOP + 12
        return stadium_path(((cx - w / 2) * k, (cy - h / 2) * k, w * k, h * k))
    return circle_path(cx * k, cy * k, (layout.PIT_RADIUS + 7) * k)


def _band(run, width: float, offset):
    """A strip width wide along part of a path, as a polygon."""
    ox, oy = offset
    half = width / 2
    outer = [(x + nx * half + ox, y + ny * half + oy) for x, y, nx, ny in run]
    inner = [(x - nx * half + ox, y - ny * half + oy) for x, y, nx, ny in reversed(run)]
    return outer + inner


def stroke_path(surface: pygame.Surface, color, path, width: float, offset=(0, 0)) -> None:
    """A solid line along a whole path."""
    pygame.draw.polygon(surface, color, _band(path, width, offset))


def fill_path(surface: pygame.Surface, color, path, offset=(0, 0)) -> None:
    ox, oy = offset
    pygame.draw.polygon(surface, color, [(x + ox, y + oy) for x, y, _, _ in path])


def dashed(surface: pygame.Surface, color, path, width: float, dash: float, gap: float, offset=(0, 0)) -> None:
    """A dashed line along a path: dash long, then gap free, and so on."""
    run = []
    walked = 0.0
    previous = None
    for point in path:
        if previous:
            walked += math.hypot(point[0] - previous[0], point[1] - previous[1])
        previous = point
        if walked % (dash + gap) < dash:
            run.append(point)
        elif run:
            if len(run) > 1:
                pygame.draw.polygon(surface, color, _band(run, width, offset))
            run = []
    if len(run) > 1:
        pygame.draw.polygon(surface, color, _band(run, width, offset))


def translucent(surface: pygame.Surface, bounds: pygame.Rect, alpha: float, paint) -> None:
    """Paints onto a see-through layer over bounds, then lays it on surface at alpha."""
    if alpha <= 0 or bounds.width <= 0 or bounds.height <= 0:
        return
    layer = pygame.Surface(bounds.size, pygame.SRCALPHA)
    paint(layer, (-bounds.x, -bounds.y))
    layer.set_alpha(round(min(alpha, 1.0) * 255))
    surface.blit(layer, bounds.topleft)


def draw_stone(surface: pygame.Surface, center, r: float, color, k: float) -> None:
    """A pebble with a dark rim and a shine."""
    cx, cy = center
    pygame.draw.circle(surface, mix(color, BLACK, 0.38), (cx, cy), r + 0.6 * k)
    pygame.draw.circle(surface, color, (cx, cy), max(1.0, r - 0.6 * k))
    pygame.draw.circle(surface, mix(color, theme.WHITE, 0.55), (cx - r * 0.32, cy - r * 0.36), r * 0.34)
