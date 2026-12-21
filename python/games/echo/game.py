"""The logic of Echo as small functions, in the order in which the exercises
in learn/echo/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from typing import Callable

from games.echo.model import LIT_PART, PAD_COUNT, Pad, Sequence


def pad_for_key(key: str) -> Pad | None:
    """The pad a key presses: 1 to 4 or an arrow, and None for any other key.
    key is the key's name, as pygame.key.name() gives it."""
    if key == "1" or key == "up":
        return 0
    if key == "2" or key == "right":
        return 1
    if key == "3" or key == "left":
        return 2
    if key == "4" or key == "down":
        return 3
    return None


def is_round_complete(sequence: Sequence, presses: Sequence) -> bool:
    """Whether as many pads were pressed as the sequence has."""
    return len(presses) == len(sequence)


def extend_sequence(sequence: Sequence, random: Callable[[], float] = random.random) -> Sequence:
    """A new sequence: the same pads, and one random pad at the end."""
    return [*sequence, int(random() * PAD_COUNT)]


def is_correct_so_far(sequence: Sequence, presses: Sequence) -> bool:
    """Whether every press so far is the pad at the same place in the sequence."""
    for i in range(len(presses)):
        if presses[i] != sequence[i]:
            return False
    return True


def lit_pad_at(sequence: Sequence, seconds: float, speed: float) -> Pad | None:
    """The pad lit seconds after the playback began, at speed pads a second,
    or None when none is: between two pads, and after the last."""
    turns = seconds * speed
    place = int(turns)
    if place >= len(sequence):
        return None
    if turns - place >= LIT_PART:
        return None
    return sequence[place]


def speed_for(round: int) -> float:
    """How many pads a second the playback shows in round round."""
    return min(2 + (round - 1) * 0.25, 4)


def best_after(best: int, score: int) -> int:
    """The best score after a game that scored score: the higher one."""
    return max(best, score)
