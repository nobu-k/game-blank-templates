"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step function takes `rules`: the module with
the step functions.
"""

from __future__ import annotations

import random as randomness
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.memory.model import Card, Cards, GameState


def deal(rules: ModuleType, size: int, random: Callable[[], float] = randomness.random) -> Cards:
    """A shuffled set of face-down pairs for a table of size x size cards."""
    return [Card(picture, "down") for picture in rules.shuffle(rules.make_pairs(size * size // 2), random)]


def face_up_cards(cards: Cards) -> Cards:
    """The cards turned over in the current turn."""
    return [card for card in cards if card.status == "up"]


def start_game(size: int, cards: Cards, best: dict[int, int | None]) -> GameState:
    return GameState(size, cards, 0, best, False)


def flip(rules: ModuleType, state: GameState, index: int) -> GameState:
    if not rules.can_flip(state.cards, index):
        return state
    cards = [replace(card, status="up") if each == index else card for each, card in enumerate(state.cards)]
    return replace(state, cards=cards, flips=state.flips + 1)


def end_turn(rules: ModuleType, state: GameState) -> GameState:
    if len(face_up_cards(state.cards)) < 2:
        return state
    cards = rules.end_turn(state.cards)
    if not rules.is_won(cards):
        return replace(state, cards=cards)
    before = state.best.get(state.size)
    best = rules.best_after(before, rules.turns_taken(state.flips))
    return replace(state, cards=cards, best={**state.best, state.size: best}, is_record=best != before)


def new_game(rules: ModuleType, state: GameState, size: int, random: Callable[[], float] = randomness.random) -> GameState:
    return start_game(size, deal(rules, size, random), state.best)


def read_best(stored) -> dict[int, int | None]:
    """Best scores from whatever was stored, keeping only sensible numbers."""
    best: dict[int, int | None] = {4: None, 6: None}
    if isinstance(stored, dict):
        for size in best:
            turns = stored.get(str(size))
            if isinstance(turns, int) and not isinstance(turns, bool) and turns > 0:
                best[size] = turns
    return best
