"""The logic of Code Breaker as small functions, in the order in which the
exercises in learn/codebreaker/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from typing import Callable

from games.codebreaker.model import CODE_LENGTH, COLORS, Answer, Code, Turn


def add_peg(guess: Code, color: int) -> Code:
    """The guess with one more peg of color at the end, unless it is full."""
    return [*guess, color] if len(guess) < CODE_LENGTH else guess


def remove_peg(guess: Code) -> Code:
    """The guess without its last peg."""
    return guess[:-1]


def is_complete(guess: Code) -> bool:
    """Whether the guess has all its pegs, so it can be checked."""
    return len(guess) == CODE_LENGTH


def random_code(length: int, colors: int, random: Callable[[], float] = random.random) -> Code:
    """A code of length random colors from 0 up to, but not including, colors."""
    return [int(random() * colors) for _ in range(length)]


def exact_matches(code: Code, guess: Code) -> int:
    """How many places have the same color in the code and in the guess."""
    return sum(1 for mine, theirs in zip(code, guess) if mine == theirs)


def color_counts(pegs: Code) -> list[int]:
    """How many times each color is in the list: counts[color]."""
    counts = [0] * COLORS
    for color in pegs:
        counts[color] += 1
    return counts


def answer(code: Code, guess: Code) -> Answer:
    """The answer to a guess: pegs of a right color in the right place, and pegs
    of a right color in the wrong place. A color counts only as often as it is
    in the code."""
    right_place = exact_matches(code, guess)
    in_code = color_counts(code)
    in_guess = color_counts(guess)
    right_color = sum(min(in_code[color], in_guess[color]) for color in range(COLORS))
    return Answer(right_place, right_color - right_place)


def is_solved(answer: Answer) -> bool:
    """Whether the answer means the code is cracked."""
    return answer.right_place == CODE_LENGTH


def all_codes(length: int, colors: int) -> list[Code]:
    """Every code of length pegs with colors from 0 up to colors, each once."""
    codes: list[Code] = [[]]
    for _ in range(length):
        codes = [[*code, color] for code in codes for color in range(colors)]
    return codes


def still_possible(codes: list[Code], history: list[Turn]) -> list[Code]:
    """The codes that could still be the hidden one: those that would have given
    the same answer to every guess so far."""
    return [code for code in codes if all(answer(code, turn.guess) == turn.answer for turn in history)]
