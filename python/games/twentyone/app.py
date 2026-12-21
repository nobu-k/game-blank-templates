"""Twenty-One on the screen: the table, the cards, the numbers, the buttons and
the animations. Every rule comes from self.rules, so this runs on a learner's
functions too."""

from __future__ import annotations

import math
import random
from dataclasses import dataclass
from types import ModuleType

import pygame

from games.shared import storage, theme, ui
from games.shared.app import GameApp
from games.shared.theme import ease_in_out, ease_out_cubic, mix
from games.twentyone import state as play
from games.twentyone.cards import SUIT_SYMBOLS
from games.twentyone.model import BETS, DEAL_GAP, DEALER_PAUSE, Card, GameState
from games.twentyone.pictures import SHADOW_MARGIN, card_back, card_face, card_shadow, draw_chip, spaced_text

BEST_KEY = "twentyone.best"

#: How long a card takes to fly from the deck to its place, in seconds.
FLIGHT = 0.42
#: How long the dealer's hidden card takes to turn over.
TURN = 0.45
#: The tags (Bust, Twenty-one) and the banner pop up after these waits.
TAG_WAIT, TAG_POP = 0.3, 0.24
BANNER_WAIT, BANNER_WAIT_NATURAL, BANNER_POP = 0.65, 1.0, 0.26
#: The last round's banner stays in view this long before the result panel.
RESULT_WAIT = 1.4
#: The height of the space between the two hands.
MIDDLE = 56
#: The widest the game gets, as on the web.
MAX_WIDTH = 928

LABEL = (195, 209, 219)
FELT_TEXT = mix(theme.BOARD, theme.WHITE, 0.3)
TOTAL_FILL = mix(theme.BOARD, theme.WHITE, 0.14)
DECK_EDGE = mix(theme.BOARD, theme.WHITE, 0.2)
#: Text on the red, yellow and green pills.
ON_RED, ON_YELLOW, ON_GREEN = (61, 8, 5), (74, 50, 0), (5, 48, 27)

TITLES = {"natural": "Twenty-one!", "win": "You win", "push": "Push", "lose": "Dealer wins"}

def is_number(value) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)


@dataclass
class Look:
    """How one card on the table moves."""

    #: It waits this long at the deck before it flies, for the deal's order.
    delay: float
    #: Dealt face down: the dealer's hidden card.
    face_down: bool
    #: Seconds since it appeared.
    age: float = 0.0
    #: For a card dealt face down: how far it has turned face up, 0 to 1.
    shown: float = 0.0
    #: Where it is in its hand, in pixels from the left. It glides when the hand closes up.
    x: float | None = None


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state = play.start_game(rules, play.read_best(storage.load(BEST_KEY, None)))
        #: Each card on the table by (round, "dealer" or "player", index).
        self.looks: dict[tuple[int, str, int], Look] = {}
        self.dealer_wait = 0.0
        #: Each hand's tag, and how long it has shown.
        self.tags: dict[str, tuple[str | None, float]] = {"dealer": (None, 0.0), "player": (None, 0.0)}
        self.banner: tuple[int, bool] | None = None
        self.banner_age = 0.0
        self.over_for = 0.0
        self.frame_seconds = 0.0
        #: Keys held down, so that holding H doesn't hit again and again.
        self.held: set[int] = set()
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.bet_choices = [ui.Choice(str(bet), lambda bet=bet: self.pick_bet(bet)) for bet in BETS]
        self.hit_button = ui.KeyButton("Hit", "H", self.hit)
        self.stand_button = ui.KeyButton("Stand", "S", self.stand)
        self.deal_button = ui.KeyButton("Deal", "enter", self.deal, primary=True)
        self.new_button = ui.Button("New game", self.new_game)
        self.result_button = ui.Button("New game", self.new_game, primary=True)

    # Actions

    def change(self, state: GameState) -> None:
        if state.best != self.state.best and is_number(state.best):
            # A step that isn't finished yet can give odd numbers: keep the last good one.
            storage.save(BEST_KEY, state.best)
        self.state = state

    def pick_bet(self, bet: int) -> None:
        self.change(play.pick_bet(self.state, bet))

    def deal(self) -> None:
        self.change(play.deal(self.rules, self.state, random.random))

    def hit(self) -> None:
        self.change(play.hit(self.rules, self.state))

    def stand(self) -> None:
        self.change(play.stand(self.rules, self.state))

    def new_game(self) -> None:
        self.change(play.new_game(self.rules, self.state))

    # What is going on

    def is_over(self) -> bool:
        return play.is_over(self.state)

    def result_shown(self) -> bool:
        return self.is_over() and self.over_for > RESULT_WAIT

    def short(self, card: Card | None) -> str:
        """A card as the line under the table says it, such as Q♥."""
        if card is None:
            return "nothing"
        return f"{self.rules.card_label(card)}{SUIT_SYMBOLS.get(card.suit, '')}"

    def describe(self) -> str:
        """What just happened, for the line under the table."""
        state = self.state
        rules = self.rules
        player, dealer = state.player, state.dealer
        if state.phase == "player":
            ask = "Hit (H) or stand (S)?"
            you = rules.hand_value(player)
            if len(player) <= 2:
                return f"You have {you}, the dealer shows {rules.hand_value(dealer[:1])}. {ask}"
            return f"You drew {self.short(player[-1])}: {you}. {ask}"
        if state.phase == "dealer":
            total = rules.hand_value(dealer)
            if len(dealer) <= 2:
                return f"The dealer turns over {self.short(dealer[1] if len(dealer) > 1 else None)}: {total}."
            return f"The dealer drew {self.short(dealer[-1])}: {total}."
        if state.result is None:
            return "Pick a bet, then press Enter to deal."
        you, them = rules.hand_value(player), rules.hand_value(dealer)
        if state.result == "natural":
            line = "Twenty-one with your first two cards!"
        elif state.result == "win":
            line = f"The dealer busts with {them}." if rules.is_bust(dealer) else f"You win, {you} against {them}."
        elif state.result == "push":
            line = f"A push, {you} against {them}."
        elif state.result == "lose":
            if rules.is_bust(player):
                line = f"Bust with {you}."
            elif rules.is_natural(dealer):
                line = "The dealer has twenty-one."
            else:
                line = f"The dealer wins, {them} against {you}."
        else:
            line = f"{state.result}."
        won = state.won
        chips = f" +{won} chips." if is_number(won) and won > 0 else f" −{-won} chips." if is_number(won) and won < 0 else ""
        return line + chips

    def shown(self, who: str) -> int:
        """How many cards of a hand, from the start, everybody can see."""
        if who == "dealer":
            return len(play.visible_dealer_cards(self.state))
        return len(self.state.player)

    def tag_of(self, cards: list[Card]) -> str | None:
        if self.rules.is_bust(cards):
            return "Bust"
        if self.rules.is_natural(cards):
            return "Twenty-one"
        return None

    # Input

    def handle_event(self, event: pygame.event.Event) -> None:
        buttons = [*self.bet_choices, self.hit_button, self.stand_button, self.deal_button, self.new_button]
        if self.result_shown():
            buttons.append(self.result_button)
        if any(button.handle(event) for button in buttons):
            return
        if event.type == pygame.KEYUP:
            self.held.discard(event.key)
        elif event.type == pygame.WINDOWFOCUSLOST:
            self.held.clear()
        elif event.type == pygame.KEYDOWN:
            repeated = event.key in self.held
            self.held.add(event.key)
            if repeated or event.mod & (pygame.KMOD_CTRL | pygame.KMOD_ALT | pygame.KMOD_META):
                return
            if event.key == pygame.K_h:
                self.hit()
            elif event.key == pygame.K_s:
                self.stand()
            elif event.key in (pygame.K_RETURN, pygame.K_KP_ENTER):
                if self.is_over():
                    self.new_game()
                else:
                    self.deal()

    # Time

    def update(self, seconds: float) -> None:
        self.frame_seconds = seconds
        # The dealer takes one card at a time, with a pause to watch each one.
        if self.state.phase == "dealer":
            self.dealer_wait += seconds
            if self.dealer_wait >= DEALER_PAUSE:
                self.dealer_wait = 0.0
                self.change(play.dealer_draws(self.rules, self.state))
        else:
            self.dealer_wait = 0.0

        state = self.state
        alive = set()
        for who, hand in (("dealer", state.dealer), ("player", state.player)):
            shown = self.shown(who)
            for index in range(len(hand)):
                key = (state.round, who, index)
                alive.add(key)
                look = self.looks.get(key)
                if look is None:
                    # The deal goes you, dealer, you, dealer: the first two cards of
                    # each hand wait their turn. Later cards come one at a time.
                    delay = (index * 2 + (1 if who == "dealer" else 0)) * DEAL_GAP if index < 2 else 0.0
                    self.looks[key] = Look(delay, index >= shown)
                    continue
                look.age += seconds
                if look.face_down and index < shown:
                    look.shown = min(1.0, look.shown + seconds / TURN)
            visible = state.dealer[:shown] if who == "dealer" else state.player
            tag = self.tag_of(visible)
            before, age = self.tags[who]
            self.tags[who] = (tag, age + seconds if tag == before else 0.0)
        self.looks = {key: look for key, look in self.looks.items() if key in alive}

        # The banner shows once a round is over, and pops up after a wait.
        banner = (state.round, state.result is not None and state.phase == "ready")
        if banner != self.banner:
            self.banner, self.banner_age = banner, 0.0
        else:
            self.banner_age += seconds
        self.over_for = self.over_for + seconds if self.is_over() else 0.0

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        state = self.state
        column = pygame.Rect(0, rect.y, min(rect.width, MAX_WIDTH), rect.height)
        column.centerx = rect.centerx
        stats = [ui.Stat("Chips", str(state.chips)), ui.Stat("Bet", str(state.bet)), ui.Stat("Best", str(state.best))]
        top = ui.header(surface, column, "Twenty-One", stats) + 14

        # Sizes follow the width of the table, as on the web, unless the height is short.
        width = column.width - 20
        narrow = width <= 544
        label_height = 24 if narrow else 28
        pad_x, pad_y, gap = (width * 0.025, width * 0.025, width * 0.03) if narrow else (width * 0.03, width * 0.02, width * 0.04)
        fixed = 2 * pad_y + 2 * (label_height + 6) + MIDDLE
        room = rect.bottom - 40 - 38 - 10 - (top + 10)
        card_width = int(max(30, min(width * (0.185 if narrow else 0.13), (room - fixed) / 2.8)))
        card_height = round(card_width * 1.4)
        board = pygame.Rect(column.x + 10, top + 10, width, round(fixed + 2 * card_height))
        self.board_rect = board
        ui.board_frame(surface, board)

        left = board.x + pad_x
        side = board.right - pad_x - card_width
        hand_width = side - gap - left
        dealer_y = board.y + pad_y + label_height + 6
        middle_y = dealer_y + card_height
        player_y = middle_y + MIDDLE
        deck = pygame.Rect(round(side), round(dealer_y), card_width, card_height)
        font = max(13, min(16, round(width * 0.02)))

        self.draw_label(surface, "Dealer", "dealer", left, board.y + pad_y + label_height / 2, font)
        self.draw_hand(surface, "dealer", state.dealer, left, dealer_y, hand_width, card_width, deck)
        self.draw_deck(surface, deck, font, board.y + pad_y + label_height / 2)
        self.draw_middle(surface, pygame.Rect(board.x, round(middle_y), board.width, MIDDLE), width)
        self.draw_hand(surface, "player", state.player, left, player_y, hand_width, card_width, deck)
        self.draw_label(surface, "You", "player", left, player_y + card_height + 6 + label_height / 2, font)
        chip_center = (side + card_width / 2, player_y + card_height / 2)
        draw_chip(surface, chip_center, min(card_width, 76), str(state.bet))
        ui.text(surface, "Bet", font, LABEL, (round(chip_center[0]), round(player_y + card_height + 6 + label_height / 2)), "center", bold=True)

        over = self.is_over()
        readout = self.describe() + (" Out of chips." if over else "")
        readout_y = board.bottom + 20
        ui.text(surface, readout, 16, theme.MUTED, (column.x, readout_y), symbols=True)

        controls_y = readout_y + 38
        selected = BETS.index(state.bet) if state.bet in BETS else None
        can_bet = state.phase == "ready" and not over
        # Bets you can't pay are disabled.
        affordable = [can_bet and bet <= state.chips for bet in BETS]
        ui.choice_row(surface, "Bet", self.bet_choices, column.x, controls_y, selected=selected, enabled=affordable)
        self.hit_button.enabled = state.phase == "player" and len(state.deck) > 0
        self.stand_button.enabled = state.phase == "player"
        self.deal_button.enabled = can_bet
        actions = [self.hit_button, self.stand_button, self.deal_button, self.new_button]
        ui.layout_row(actions, column.right, controls_y, align="right")
        for button in actions:
            button.draw(surface)

        if self.result_shown():
            badge = "New best" if state.peak > state.best_before else None
            ui.result_panel(surface, board, "Out of chips", ["The most chips you had in this game:"], str(state.peak), badge, self.result_button)

    def draw_label(self, surface: pygame.Surface, name: str, who: str, x: float, middle: float, font: int) -> None:
        """A hand's name, with its total and a tag when it's bust or a natural."""
        cards = self.state.dealer[: self.shown("dealer")] if who == "dealer" else self.state.player
        right = ui.text(surface, name, font, LABEL, (round(x), round(middle)), "midleft", bold=True).right
        if not cards:
            return
        right = ui.pill(surface, str(self.rules.hand_value(cards)), font, theme.WHITE, TOTAL_FILL, right + 6, middle)
        tag, age = self.tags[who]
        if tag:
            color, fill = (ON_RED, theme.RED) if tag == "Bust" else (ON_YELLOW, theme.YELLOW)
            size = round(font * 0.875)
            layer = pygame.Surface((ui.pill_width(tag, size), 28), pygame.SRCALPHA)
            ui.pill(layer, tag, size, color, fill, 0, 14)
            ui.popped(surface, layer, layer.get_rect(midleft=(round(right + 6), round(middle))), (age - TAG_WAIT) / TAG_POP)

    def draw_hand(self, surface: pygame.Surface, who: str, cards: list[Card], left: float, y: float, width: float, card_width: int, deck: pygame.Rect) -> None:
        """The cards of a hand, overlapping more as it grows, so they always fit."""
        count = len(cards)
        step = min(card_width * 1.1, (width - card_width) / max(count - 1, 1))
        ease = min(1.0, self.frame_seconds * 14)
        for index, card in enumerate(cards):
            look = self.looks.get((self.state.round, who, index))
            if look is None:
                continue
            target = index * step
            look.x = target if look.x is None else look.x + (target - look.x) * ease
            place = pygame.Rect(round(left + look.x), round(y), card_width, round(card_width * 1.4))
            flight = (look.age - look.delay) / FLIGHT
            along = ease_out_cubic(flight) if flight > 0 else 0.0
            at = (deck.x + (place.x - deck.x) * along, deck.y + (place.y - deck.y) * along)
            # How far it is turned away: 0 face up, 1 face down.
            if look.face_down:
                turned = 1 - ease_in_out(look.shown)
            else:
                turned = 1 - ease_in_out(flight)
            self.draw_card(surface, card, pygame.Rect(round(at[0]), round(at[1]), place.width, place.height), turned)

    def draw_card(self, surface: pygame.Surface, card: Card, rect: pygame.Rect, turned: float) -> None:
        """A card turned away by turned, 0 to 1: it gets narrower until it shows
        its edge, then wider again with its other side."""
        if turned > 0.5:
            image = card_back(rect.width)
        else:
            image = card_face(card.rank, card.suit, str(self.rules.card_label(card)), rect.width)
        squeeze = abs(math.cos(math.pi * turned))
        shade = card_shadow(rect.width)
        if squeeze < 0.999:
            width = max(1, round(rect.width * squeeze))
            image = pygame.transform.smoothscale(image, (width, rect.height))
            shade = pygame.transform.smoothscale(shade, (width + SHADOW_MARGIN * 2, shade.get_height()))
        surface.blit(shade, shade.get_rect(center=rect.center))
        surface.blit(image, image.get_rect(center=rect.center))

    def draw_deck(self, surface: pygame.Surface, deck: pygame.Rect, font: int, label_middle: float) -> None:
        """The deck, a little stack in the corner, with how many cards are left."""
        count = len(self.state.deck)
        right = ui.text(surface, "Deck", font, LABEL, (deck.x, round(label_middle)), "midleft", bold=True).right
        ui.pill(surface, str(count), font, theme.WHITE, TOTAL_FILL, right + 6, label_middle)
        dashed_rect(surface, DECK_EDGE, deck)
        layers = min(3, math.ceil(count / 12))
        for layer in range(layers):
            offset = (layers - 1 - layer) * 2
            back = deck.move(-offset, -offset)
            surface.blit(card_shadow(deck.width), (back.x - SHADOW_MARGIN, back.y - SHADOW_MARGIN))
            surface.blit(card_back(deck.width), back)

    def draw_middle(self, surface: pygame.Surface, middle: pygame.Rect, width: int) -> None:
        """The rules on the felt, or once a round is over, the big line saying how it went."""
        state = self.state
        if state.result is None or state.phase != "ready":
            size = max(10, min(14, round(width * 0.016)))
            baseline = middle.centery + ui.font(size, True).get_ascent() // 2 - 1
            spaced_text(surface, "TWENTY-ONE PAYS 3 TO 2 · DEALER STANDS ON 17", size, FELT_TEXT, middle.centerx, baseline, spacing=0.1, anchor="center")
            return
        rules = self.rules
        title = TITLES.get(state.result, str(state.result))
        if state.result == "win" and rules.is_bust(state.dealer):
            title = "Dealer busts"
        if state.result == "lose" and rules.is_bust(state.player):
            title = "Bust"
        size = max(20, min(32, round(width * 0.036)))
        won = state.won
        delta = None
        if is_number(won) and won != 0:
            delta = (f"+{won}", ON_GREEN, theme.GREEN) if won > 0 else (f"−{-won}", ON_RED, theme.RED)
        title_width = ui.text_size(title, size, bold=True)[0]
        small = round(size * 0.75)
        total = title_width + (round(size * 0.6) + ui.pill_width(delta[0], small, 0.55) if delta else 0)
        layer = pygame.Surface((total, middle.height), pygame.SRCALPHA)
        ui.text(layer, title, size, theme.WHITE, (0, middle.height // 2), "midleft", bold=True)
        if delta:
            text, color, fill = delta
            ui.pill(layer, text, small, color, fill, title_width + round(size * 0.6), middle.height // 2, padding=0.55)
        # A natural ends the round before the deal has landed: wait a little longer.
        wait = BANNER_WAIT_NATURAL if len(state.player) == 2 and len(state.dealer) == 2 else BANNER_WAIT
        ui.popped(surface, layer, layer.get_rect(center=middle.center), (self.banner_age - wait) / BANNER_POP)


def dashed_rect(surface: pygame.Surface, color, rect: pygame.Rect, dash: int = 4) -> None:
    """A rectangle's outline in short dashes: the deck's place, once it's empty."""
    r = round(rect.width * 0.07)
    for x in range(rect.x + r, rect.right - r, dash * 2):
        end = min(x + dash, rect.right - r)
        pygame.draw.line(surface, color, (x, rect.y), (end, rect.y))
        pygame.draw.line(surface, color, (x, rect.bottom - 1), (end, rect.bottom - 1))
    for y in range(rect.y + r, rect.bottom - r, dash * 2):
        end = min(y + dash, rect.bottom - r)
        pygame.draw.line(surface, color, (rect.x, y), (rect.x, end))
        pygame.draw.line(surface, color, (rect.right - 1, y), (rect.right - 1, end))
