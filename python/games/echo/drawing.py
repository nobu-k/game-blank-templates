"""Sequences and playbacks as text, for tests and for the learner's checks."""

from __future__ import annotations


def describe_all(results) -> str:
    """Several results in a row, such as 0, 1, 2, 3."""
    return ", ".join(map(repr, results))


def timeline(sequence: list[int], speed: float) -> str:
    """When each pad of sequence is lit during a playback at speed, one mark
    per quarter of a turn, under the seconds at which each turn starts."""
    seconds = "".join(f"{turn / speed:<4g}" for turn in range(len(sequence) + 1)).rstrip()
    marks = "".join(f"{pad}{pad}{pad}." for pad in sequence)
    return f"seconds  {seconds}\nlit pad  {marks}"
