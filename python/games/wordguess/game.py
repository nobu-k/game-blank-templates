"""The logic of Word Guess as small functions, in the order in which the
exercises in learn/wordguess/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from typing import Callable

from games.wordguess.model import ALPHABET, BLANK, Entry, LetterState, Streak


def masked_word(word: str, guessed: list[str]) -> str:
    """The word as the player sees it: the letters found so far, and BLANK for every other one."""
    shown = ""
    for letter in word:
        shown += letter if letter in guessed else BLANK
    return shown


def letter_for_key(key: str) -> str | None:
    """The capital letter a key on the keyboard stands for, or None for any other key."""
    letter = key.upper()
    return letter if len(key) == 1 and letter in ALPHABET else None


def is_miss(word: str, letter: str) -> bool:
    """Whether the letter is not in the word."""
    return letter not in word


def misses_left(word: str, guessed: list[str], chances: int) -> int:
    """The chances left: one less for every guessed letter that isn't in the word."""
    left = chances
    for letter in guessed:
        if is_miss(word, letter):
            left -= 1
    return left


def add_guess(guessed: list[str], letter: str) -> list[str]:
    """The guessed letters with letter at the end, unless it was guessed already."""
    return guessed if letter in guessed else [*guessed, letter]


def letter_state(word: str, guessed: list[str], letter: str) -> LetterState:
    """How the key for letter looks: not tried yet, right or wrong."""
    if letter not in guessed:
        return "unused"
    return "wrong" if is_miss(word, letter) else "right"


def is_won(word: str, guessed: list[str]) -> bool:
    """Whether every letter of the word has been found."""
    return BLANK not in masked_word(word, guessed)


def pick_word(words: list[Entry], random: Callable[[], float] = random.random) -> Entry:
    """A random word, with its clue, from the list."""
    return words[int(random() * len(words))]


def streak_after(streak: Streak, won: bool) -> Streak:
    """The streak after a game: one longer after a win, back to 0 after a loss.
    The best is the longest one yet."""
    current = streak.current + 1 if won else 0
    return Streak(current, max(streak.best, current))
