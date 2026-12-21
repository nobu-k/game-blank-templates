"""The shapes of Word Guess's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal

#: Wrong letters before the game is lost: one balloon for each.
CHANCES = 7

#: Every letter there is to guess, in the order of the keys on the screen.
ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"

#: What masked_word shows in place of a letter that isn't found yet.
BLANK = "_"


@dataclass(frozen=True)
class Entry:
    """A word to guess, and its clue."""

    #: In capital letters, such as 'BANANA'.
    word: str
    #: What kind of thing it is, such as 'Food'.
    category: str


#: How the key for a letter looks: not tried yet, in the word, or not in it.
LetterState = Literal["unused", "right", "wrong"]


@dataclass(frozen=True)
class Streak:
    #: Games won in a row, up to now.
    current: int
    #: The longest streak so far.
    best: int


Status = Literal["playing", "won", "lost"]


@dataclass(frozen=True)
class News:
    """What the line under the board talks about: the last thing that happened.

    "skipped" means a new word was asked for in the middle of a streak. For
    "right", "wrong" and "again", letter is the letter that was guessed."""

    kind: Literal["start", "skipped", "right", "wrong", "again"]
    letter: str = ""


@dataclass(frozen=True)
class GameState:
    entry: Entry
    #: Every letter guessed in this game, oldest first.
    guessed: list[str]
    status: Status
    streak: Streak
    #: Whether this game's win made a new best streak.
    is_record: bool
    news: News
    #: Goes up with every new game, so the screen can start its pictures afresh.
    round: int = 0
