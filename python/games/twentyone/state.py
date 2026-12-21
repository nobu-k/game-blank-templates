"""Puts the functions in game.py together into a game that can be played.

Every function here that uses a rule takes `rules`: the module with the step
functions.
"""

from __future__ import annotations

import math
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.twentyone.model import BETS, DEFAULT_BET, MIN_BET, START_CHIPS, Card, GameState


def affordable_bet(bet: int, chips: int) -> int:
    """The highest bet you can pay, up to bet, or the lowest bet if you can pay none."""
    allowed = [each for each in BETS if each <= min(bet, chips)]
    return allowed[-1] if allowed else MIN_BET


def is_over(state: GameState) -> bool:
    """Whether you have too few chips left for another round."""
    return state.phase == "ready" and not (state.chips >= MIN_BET)


def visible_dealer_cards(state: GameState) -> list[Card]:
    """The dealer's cards you can see: the second one stays hidden during your turn."""
    return state.dealer[:1] if state.phase == "player" else list(state.dealer)


def read_best(stored) -> int:
    """The most chips from whatever was stored. You always start with START_CHIPS."""
    if isinstance(stored, (int, float)) and not isinstance(stored, bool) and math.isfinite(stored):
        return max(START_CHIPS, math.floor(stored))
    return START_CHIPS


def start_game(rules: ModuleType, best: int, bet: int = DEFAULT_BET, round: int = 0) -> GameState:
    return GameState(
        chips=START_CHIPS,
        bet=affordable_bet(bet, START_CHIPS),
        picked_bet=bet,
        deck=list(rules.new_deck()),
        player=[],
        dealer=[],
        phase="ready",
        result=None,
        won=0,
        peak=START_CHIPS,
        best=best,
        best_before=best,
        round=round,
    )


def settle(rules: ModuleType, state: GameState) -> GameState:
    """Ends the round: works out who won and pays the bet."""
    result = rules.outcome(state.player, state.dealer)
    won = rules.payout(state.bet, result)
    chips = state.chips + won
    return replace(
        state,
        phase="ready",
        result=result,
        won=won,
        chips=chips,
        bet=affordable_bet(state.picked_bet, chips),
        peak=max(state.peak, chips),
        best=max(state.best, chips),
    )


def dealer_turn(rules: ModuleType, state: GameState) -> GameState:
    """You stand: the dealer turns over the hidden card and maybe draws."""
    after = replace(state, phase="dealer")
    if rules.dealer_should_hit(after.dealer) and len(after.deck) > 0:
        return after
    return settle(rules, after)


def after_player_card(rules: ModuleType, state: GameState) -> GameState:
    """After each of your cards: a bust ends the round, and 21 can't get better."""
    if rules.is_bust(state.player):
        return settle(rules, state)
    if rules.hand_value(state.player) == 21:
        return dealer_turn(rules, state)
    return state


def deal_from(rules: ModuleType, state: GameState, deck: list[Card]) -> GameState:
    """Starts a round with this deck: you, the dealer, you, then the dealer's hidden card."""
    player: list[Card] = []
    dealer: list[Card] = []
    rest = list(deck)
    for hand in [player, dealer, player, dealer]:
        if not rest:
            break
        hand.append(rest.pop(0))
    after = replace(state, deck=rest, player=player, dealer=dealer, phase="player", result=None, won=0, round=state.round + 1)
    # With a natural on either side, the round is over at once.
    if rules.is_natural(player) or rules.is_natural(dealer):
        return settle(rules, after)
    return after_player_card(rules, after)


def pick_bet(state: GameState, bet: int) -> GameState:
    if state.phase != "ready" or bet not in BETS or bet > state.chips:
        return state
    return replace(state, bet=bet, picked_bet=bet)


def deal(rules: ModuleType, state: GameState, random: Callable[[], float]) -> GameState:
    if state.phase != "ready" or is_over(state):
        return state
    return deal_from(rules, state, rules.shuffle(rules.new_deck(), random))


def hit(rules: ModuleType, state: GameState) -> GameState:
    if state.phase != "player" or len(state.deck) == 0:
        return state
    return after_player_card(rules, replace(state, player=[*state.player, state.deck[0]], deck=state.deck[1:]))


def stand(rules: ModuleType, state: GameState) -> GameState:
    if state.phase != "player":
        return state
    return dealer_turn(rules, state)


def dealer_draws(rules: ModuleType, state: GameState) -> GameState:
    """The dealer's next card, which the app asks for after a pause."""
    if state.phase != "dealer":
        return state
    if len(state.deck) == 0:
        return settle(rules, state)
    after = replace(state, dealer=[*state.dealer, state.deck[0]], deck=state.deck[1:])
    if rules.dealer_should_hit(after.dealer) and len(after.deck) > 0:
        return after
    return settle(rules, after)


def new_game(rules: ModuleType, state: GameState) -> GameState:
    return start_game(rules, state.best, state.picked_bet, state.round + 1)
