"""The logic of Memory as small functions, in the order in which the
exercises in learn/memory/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

import random
from dataclasses import replace
from typing import Callable

from games.memory.model import Card, Cards, Move


def can_flip(cards: Cards, index: int) -> bool:
    """Whether the card at index may be turned over now."""
    face_up = [card for card in cards if card.status == "up"]
    return cards[index].status == "down" and len(face_up) < 2


def make_pairs(pair_count: int) -> list[int]:
    """Every picture from 0 up to pair_count twice: [0, 0, 1, 1, ...]."""
    pictures = []
    for picture in range(pair_count):
        pictures.append(picture)
        pictures.append(picture)
    return pictures


def is_match(first: Card, second: Card) -> bool:
    """Whether two cards are a pair: they have the same picture."""
    return first.picture == second.picture


def end_turn(cards: Cards) -> Cards:
    """The cards after a turn: the two face-up cards are found if they are a
    pair, and face down again if not."""
    face_up = [card for card in cards if card.status == "up"]
    status = "found" if is_match(face_up[0], face_up[1]) else "down"
    return [replace(card, status=status) if card.status == "up" else card for card in cards]


def shuffle(numbers: list[int], random: Callable[[], float] = random.random) -> list[int]:
    """A new list with the same numbers in a random order: the Fisher-Yates shuffle."""
    result = list(numbers)
    for i in range(len(result) - 1, 0, -1):
        j = int(random() * (i + 1))
        result[i], result[j] = result[j], result[i]
    return result


def pairs_found(cards: Cards) -> int:
    """How many pairs have been found. Cards that are up don't count yet."""
    return len([card for card in cards if card.status == "found"]) // 2


def turns_taken(flips: int) -> int:
    """The turns taken after turning over flips cards. Two make a turn."""
    return flips // 2


def is_won(cards: Cards) -> bool:
    """Whether every card has been found."""
    return all(card.status == "found" for card in cards)


def best_after(best: int | None, turns: int) -> int | None:
    """The best score after a game won in turns: the fewest turns so far.
    best is None before the first win."""
    return turns if best is None or turns < best else best


def move_cursor(index: int, move: Move, size: int) -> int:
    """The card one move away from index, on a table size cards wide. At the
    edge, index itself."""
    col = index % size + move.col
    row = index // size + move.row
    if col < 0 or col >= size or row < 0 or row >= size:
        return index
    return row * size + col
