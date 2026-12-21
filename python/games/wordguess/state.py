"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step function takes `rules`: the module with
the step functions.
"""

from __future__ import annotations

import random as random_module
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.wordguess.model import CHANCES, Entry, GameState, News, Streak
from games.wordguess.words import WORDS


def new_entry(rules: ModuleType, random: Callable[[], float] = random_module.random) -> Entry:
    """A word for a new game."""
    return rules.pick_word(WORDS, random)


def start_game(entry: Entry, streak: Streak, round: int = 0, news: News = News("start")) -> GameState:
    return GameState(entry, [], "playing", streak, False, news, round)


def guess(rules: ModuleType, state: GameState, letter: str) -> GameState:
    """The state after guessing a letter, by clicking its key or typing it."""
    if state.status != "playing":
        return state
    guessed = rules.add_guess(state.guessed, letter)
    if len(guessed) == len(state.guessed):
        return replace(state, news=News("again", letter))

    word = state.entry.word
    news = News("wrong" if rules.is_miss(word, letter) else "right", letter)
    won = rules.is_won(word, guessed)
    lost = not won and rules.misses_left(word, guessed, CHANCES) <= 0
    if not won and not lost:
        return replace(state, guessed=guessed, news=news)

    streak = rules.streak_after(state.streak, won)
    return replace(
        state,
        guessed=guessed,
        news=news,
        status="won" if won else "lost",
        streak=streak,
        is_record=won and streak.best > state.streak.best,
    )


def press_key(rules: ModuleType, state: GameState, key: str) -> GameState:
    """The state after pressing a key: the character it types, or its name,
    such as 'a' or 'return'."""
    letter = rules.letter_for_key(key)
    return guess(rules, state, letter) if isinstance(letter, str) and letter != "" else state


def new_game(rules: ModuleType, state: GameState, random: Callable[[], float] = random_module.random) -> GameState:
    """A new word. Leaving a word halfway counts as not finding it."""
    left_halfway = state.status == "playing" and len(state.guessed) > 0
    streak = rules.streak_after(state.streak, False) if left_halfway else state.streak
    news = News("skipped") if left_halfway and state.streak.current > 0 else News("start")
    return start_game(new_entry(rules, random), streak, state.round + 1, news)
