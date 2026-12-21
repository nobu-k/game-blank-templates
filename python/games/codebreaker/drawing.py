"""Codes, answers and guesses as text, for the learner's checks and for tests."""

from __future__ import annotations

from games.codebreaker.pegs import describe_code


def describe_codes(codes) -> str:
    """One code per line, sorted, because their order doesn't matter."""
    if not isinstance(codes, list):
        return repr(codes)
    return "\n".join(sorted(repr(code) for code in codes)) or "an empty list"


def describe_history(history) -> str:
    return "\n".join(f"{turn.guess!r} got {turn.answer!r}" for turn in history) or "no guesses yet"


def in_colors(code, guess) -> list[tuple[str, str]]:
    """The code and the guess in colors, so the numbers are easier to picture."""
    return [("in colors", f"code:  {describe_code(code)}\nguess: {describe_code(guess)}")]
