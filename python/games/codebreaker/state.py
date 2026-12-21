"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step function takes `rules`: the module with
the step functions.
"""

from __future__ import annotations

import random as random_module
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.codebreaker.model import CODE_LENGTH, COLORS, MAX_GUESSES, Code, GameState, Turn


def new_code(rules: ModuleType, random: Callable[[], float] = random_module.random) -> Code:
    """A hidden code for a new game."""
    return rules.random_code(CODE_LENGTH, COLORS, random)


def start_game(code: Code, best: int | None, round: int = 0) -> GameState:
    return GameState(code, (), [], "playing", best, False, round)


def add(rules: ModuleType, state: GameState, color: int) -> GameState:
    """The state after picking a color for the next guess."""
    if state.status != "playing":
        return state
    return replace(state, guess=rules.add_peg(state.guess, color))


def remove(rules: ModuleType, state: GameState) -> GameState:
    """The state after taking back the last peg of the next guess."""
    if state.status != "playing":
        return state
    return replace(state, guess=rules.remove_peg(state.guess))


def check(rules: ModuleType, state: GameState) -> GameState:
    """The state after checking the guess, if it is complete: a win, the last
    guess gone, or the next row."""
    if state.status != "playing" or not rules.is_complete(state.guess):
        return state
    turn = Turn(state.guess, rules.answer(state.code, state.guess))
    history = (*state.history, turn)
    if rules.is_solved(turn.answer):
        guesses = len(history)
        is_record = state.best is None or guesses < state.best
        best = guesses if is_record else state.best
        return replace(state, history=history, guess=[], status="won", best=best, is_record=is_record)
    status = "lost" if len(history) >= MAX_GUESSES else "playing"
    return replace(state, history=history, guess=[], status=status)


def give_up(state: GameState) -> GameState:
    if state.status != "playing":
        return state
    return replace(state, status="gave_up")


def new_game(state: GameState, code: Code) -> GameState:
    return start_game(code, state.best, state.round + 1)
