"""Memory on the screen: the cards, the numbers, the buttons and the animations."""

from __future__ import annotations

import functools
import math
from types import ModuleType

import pygame

from games.memory import state as play
from games.memory.model import MISS_PAUSE, PAIR_PAUSE, SIZES, Card, Move
from games.memory.pictures import draw_picture, name_of, picture_of
from games.shared import storage, theme, ui
from games.shared.theme import approach, ease_out_cubic, mix
from games.shared.app import GameApp

ARROWS = {pygame.K_LEFT: Move(-1, 0), pygame.K_RIGHT: Move(1, 0), pygame.K_UP: Move(0, -1), pygame.K_DOWN: Move(0, 1)}
BEST_KEY = "memory.best"
DEFAULT_SIZE = 4

# The card colors of the web version.
CARD_WHITE = (242, 245, 247)
CARD_BACK = (42, 93, 148)
#: A found card's face: mostly the board's color, so the cards still in play stand out.
FOUND_FACE = (56, 69, 79)

FLIP_SECONDS = 0.42
LIFT_SECONDS = 0.12
DIM_SECONDS = 0.3
#: Two cards that match rise a little once they are face up.
PAIR_RISE_AFTER = 0.36


def count(amount: int, noun: str) -> str:
    return f"{amount} {noun}{'' if amount == 1 else 's'}"


def describe_turn(face_up: list[Card], is_pair: bool) -> str:
    """What the cards that are face up right now mean."""
    if not face_up:
        return "Turn over two cards to find a pair."
    first = name_of(face_up[0].picture)
    if len(face_up) == 1:
        return f"{first.capitalize()}. Where is the other one?"
    second = name_of(face_up[1].picture)
    return f"{first.capitalize()} and {second}: {'a pair!' if is_pair else 'not a pair.'}"


@functools.lru_cache(maxsize=16)
def card_back(size: int, bright: bool) -> pygame.Surface:
    """Every card has the same back: a diamond lattice inside a thin frame."""
    scale = 2
    big = size * scale
    # Under the mouse the back gets 18% brighter, as on the web.
    base = tuple(min(255, round(channel * 1.18)) for channel in CARD_BACK) if bright else CARD_BACK
    card = pygame.Surface((big, big), pygame.SRCALPHA)
    radius = round(big * 0.12)
    pygame.draw.rect(card, mix(base, (0, 0, 0), 0.22), card.get_rect(), border_radius=radius)
    pygame.draw.rect(card, base, pygame.Rect(0, 0, big, big - 2 * scale), border_radius=radius)
    lattice = pygame.Surface((big, big), pygame.SRCALPHA)
    tile = big / 4
    width = max(1, round(tile * 0.17))
    for k in range(-4, 9):
        pygame.draw.line(lattice, (255, 255, 255, 33), (k * tile - big, -big), (k * tile + big, big), width)
        pygame.draw.line(lattice, (255, 255, 255, 33), (k * tile + big, -big), (k * tile - big, big), width)
    shape = pygame.Surface((big, big), pygame.SRCALPHA)
    pygame.draw.rect(shape, (255, 255, 255, 255), shape.get_rect(), border_radius=radius)
    lattice.blit(shape, (0, 0), special_flags=pygame.BLEND_RGBA_MIN)
    card.blit(lattice, (0, 0))
    inset = round(big * 0.09)
    frame = pygame.Rect(inset, inset, big - inset * 2, big - inset * 2)
    lines = pygame.Surface((big, big), pygame.SRCALPHA)
    pygame.draw.rect(lines, (255, 255, 255, 82), frame, width=max(1, round(1.5 * scale)), border_radius=round(frame.width * 0.08))
    card.blit(lines, (0, 0))
    return pygame.transform.smoothscale(card, (size, size))


@functools.lru_cache(maxsize=512)
def card_face(picture: int, size: int, dim: int, pair: bool) -> pygame.Surface:
    """A card face up: white, or dark once found (dim from 0 to 10), with its picture."""
    scale = 2
    big = size * scale
    card = pygame.Surface((big, big), pygame.SRCALPHA)
    radius = round(big * 0.12)
    color = mix(CARD_WHITE, FOUND_FACE, dim / 10)
    pygame.draw.rect(card, mix(color, (0, 0, 0), 0.12 * (1 - dim / 10)), card.get_rect(), border_radius=radius)
    pygame.draw.rect(card, color, pygame.Rect(0, 0, big, big - 2 * scale), border_radius=radius)
    if pair:
        ink = theme.PIECES[picture_of(picture).color][1]
        pygame.draw.rect(card, ink, card.get_rect(), width=4 * scale, border_radius=radius)
    card = pygame.transform.smoothscale(card, (size, size))
    draw_picture(card, picture, card.get_rect())
    return card


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        best = play.read_best(storage.load(BEST_KEY, {}))
        self.state = play.start_game(DEFAULT_SIZE, play.deal(rules, DEFAULT_SIZE), best)
        #: The card the keyboard is on, once a card was clicked or an arrow key pressed.
        self.cursor: int | None = None
        #: Whether to show where the cursor is: after an arrow key, until the next click.
        self.keyboard = False
        self.hovered: int | None = None
        #: How long the two face-up cards have been up.
        self.waited = 0.0
        self.over_for = 0.0
        #: Per card: how far it has turned over, risen under the mouse, and gone dark.
        self.turned: dict[int, float] = {}
        self.lifted: dict[int, float] = {}
        self.dimmed: dict[int, float] = {}
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.card_rects: list[pygame.Rect] = []
        self.size_buttons = [self.size_button(size) for size in SIZES]
        self.new_button = ui.Button("New game", self.new_game)
        self.result_button = ui.Button("New game", self.new_game, primary=True)

    # Actions

    def size_button(self, size: int) -> ui.Button:
        return ui.Button(f"{size} × {size}", lambda: self.new_game(size))

    def new_game(self, size: int | None = None) -> None:
        self.state = play.new_game(self.rules, self.state, size or self.state.size)
        self.cursor = None
        self.keyboard = False
        self.waited = 0.0
        self.over_for = 0.0
        self.turned, self.lifted, self.dimmed = {}, {}, {}

    def flip(self, index: int) -> None:
        before = self.state.cards
        self.state = play.flip(self.rules, self.state, index)
        if self.state.cards is not before:
            self.waited = 0.0

    def end_turn(self) -> None:
        before = self.state.best
        self.state = play.end_turn(self.rules, self.state)
        if self.state.best != before:
            storage.save(BEST_KEY, {str(size): turns for size, turns in self.state.best.items()})

    # What is going on

    @property
    def cards(self) -> list[Card]:
        return self.state.cards

    def face_up(self) -> list[Card]:
        return play.face_up_cards(self.cards)

    def is_pair(self) -> bool:
        face_up = self.face_up()
        return len(face_up) >= 2 and bool(self.rules.is_match(face_up[0], face_up[1]))

    def is_over(self) -> bool:
        return bool(self.rules.is_won(self.cards))

    def card_at(self, pos: tuple[int, int]) -> int | None:
        for index, rect in enumerate(self.card_rects):
            if index < len(self.cards) and rect.collidepoint(pos):
                return index
        return None

    # Input

    def buttons(self) -> list[ui.Button]:
        buttons = [*self.size_buttons, self.new_button]
        if self.is_over() and self.over_for > 0.5:
            buttons.append(self.result_button)
        return buttons

    def handle_event(self, event: pygame.event.Event) -> None:
        if any(button.handle(event) for button in self.buttons()):
            return
        if event.type == pygame.MOUSEMOTION:
            self.hovered = self.card_at(event.pos)
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            index = self.card_at(event.pos)
            if index is not None:
                self.cursor = index
                self.keyboard = False
                self.flip(index)
        elif event.type == pygame.KEYDOWN:
            self.handle_key(event)

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.key in ARROWS:
            if self.cursor is None:
                self.cursor = 0
            else:
                after = self.rules.move_cursor(self.cursor, ARROWS[event.key], self.state.size)
                if isinstance(after, int) and 0 <= after < len(self.cards):
                    self.cursor = after
            self.keyboard = True
        elif event.key in (pygame.K_RETURN, pygame.K_KP_ENTER, pygame.K_SPACE) and self.cursor is not None:
            self.keyboard = True
            if self.cursor < len(self.cards):
                self.flip(self.cursor)

    # Time

    def update(self, seconds: float) -> None:
        # The app's part of a turn: leave both cards up for a moment, then end it.
        if len(self.face_up()) >= 2:
            self.waited += seconds
            if self.waited >= (PAIR_PAUSE if self.is_pair() else MISS_PAUSE):
                self.waited = 0.0
                self.end_turn()
        else:
            self.waited = 0.0
        hovered = self.hovered if self.hovered is not None and self.hovered < len(self.cards) else None
        flippable = hovered is not None and self.rules.can_flip(self.cards, hovered)
        for index, card in enumerate(self.cards):
            self.turned[index] = approach(self.turned.get(index, 0.0), 0.0 if card.status == "down" else 1.0, seconds / FLIP_SECONDS)
            lift = 1.0 if index == hovered and flippable else 0.0
            self.lifted[index] = approach(self.lifted.get(index, 0.0), lift, seconds / LIFT_SECONDS)
            self.dimmed[index] = approach(self.dimmed.get(index, 0.0), 1.0 if card.status == "found" else 0.0, seconds / DIM_SECONDS)
        self.over_for = self.over_for + seconds if self.is_over() else 0.0

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        size = self.state.size
        cards = self.cards
        pair_count = len(cards) // 2
        turns = self.rules.turns_taken(self.state.flips)
        best = self.state.best.get(size)

        side = min(rect.width - 20, rect.bottom - 90 - (rect.y + 66 + 24), 652)
        column = pygame.Rect(0, rect.y, side + 20, rect.height)
        column.centerx = rect.centerx
        stats = [
            ("Turns", str(turns)),
            ("Pairs", f"{self.rules.pairs_found(cards)}/{pair_count}"),
            ("Best", "–" if best is None else str(best)),
        ]
        top = ui.header(surface, column, "Memory", stats) + 24
        self.board_rect = pygame.Rect(column.x + 10, top, side, side)
        ui.board_frame(surface, self.board_rect)

        gap = 10 if side >= 400 else max(4, round(side * 0.025))
        card = (side - gap * (size - 1)) / size
        self.card_rects = []
        for index in range(size * size):
            col, row = index % size, index // size
            x = self.board_rect.x + round(col * (card + gap))
            y = self.board_rect.y + round(row * (card + gap))
            self.card_rects.append(pygame.Rect(x, y, round(card), round(card)))

        face_up = self.face_up()
        is_pair = self.is_pair()
        for index, each in enumerate(cards[: len(self.card_rects)]):
            self.draw_card(surface, index, each, self.card_rects[index], each.status == "up" and is_pair)
        if self.keyboard and self.cursor is not None and self.cursor < len(self.card_rects):
            ring = self.card_rects[self.cursor].inflate(10, 10)
            pygame.draw.rect(surface, CARD_WHITE, ring, width=3, border_radius=round(ring.width * 0.14))

        is_over = self.is_over()
        if is_over:
            readout = f"All {count(pair_count, 'pair')} found in {count(turns, 'turn')}."
        else:
            readout = describe_turn(face_up, is_pair)
        left = self.board_rect.x - 10
        ui.text(surface, readout, 16, theme.MUTED, (left, self.board_rect.bottom + 20))

        controls_y = self.board_rect.bottom + 52
        label = ui.text(surface, "Size", 16, theme.MUTED, (left, controls_y + 20), "midleft")
        for button, each in zip(self.size_buttons, SIZES):
            button.selected = each == size
        ui.layout_row(self.size_buttons, label.right + 10, controls_y, gap=6)
        ui.layout_row([self.new_button], self.board_rect.right + 10, controls_y, align="right")
        for button in [*self.size_buttons, self.new_button]:
            button.draw(surface)

        if is_over and self.over_for > 0.5:
            badge = "New best" if self.state.is_record else None
            lines = [f"{size} × {size}, {count(pair_count, 'pair')}"]
            ui.result_panel(surface, self.board_rect, "All pairs found!", lines, count(turns, "turn"), badge, self.result_button)

    def draw_card(self, surface: pygame.Surface, index: int, card: Card, rect: pygame.Rect, pair: bool) -> None:
        turned = ease_out_cubic(self.turned.get(index, 0.0))
        lift = round(3 * ease_out_cubic(self.lifted.get(index, 0.0)))
        grow = 1.0
        if pair:
            grow += 0.05 * max(0.0, min(1.0, (self.waited - PAIR_RISE_AFTER) / 0.2))
        if turned < 0.5:
            image = card_back(rect.width, lift > 0)
        else:
            dim = round(10 * ease_out_cubic(self.dimmed.get(index, 0.0)))
            image = card_face(card.picture, rect.width, dim, pair)
        # Turning over: the card gets narrower until it shows its edge, then wider again.
        width = max(1, round(rect.width * grow * abs(math.cos(math.pi * turned))))
        height = round(rect.height * grow)
        if (width, height) != image.get_size():
            image = pygame.transform.smoothscale(image, (width, height))
        place = image.get_rect(center=(rect.centerx, rect.centery - lift))
        surface.blit(image, place)
