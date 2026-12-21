"""Pegs and moves as text, for tests and for the learner's checks. They
describe what a learner's function returns, so they must not trust it."""

from __future__ import annotations

from typing import Any


def is_list(value: Any) -> bool:
    return isinstance(value, (list, tuple))


def describe_pegs(pegs: Any) -> str:
    """Pegs as they are written in code, such as [[3, 2], [1], []]."""
    if not is_list(pegs):
        return repr(pegs)
    each = [f"[{', '.join(repr(disc) for disc in peg)}]" if is_list(peg) else repr(peg) for peg in pegs]
    return f"[{', '.join(each)}]"


def draw_pegs(pegs: list) -> str:
    """A picture of the pegs from the side, as the screen shows them: each
    disc is its number, and | is the bare peg.

         1   |   |
         2   |   |
         3   |   |
        --- --- ---
    """
    height = max([1, *(len(peg) for peg in pegs)])
    rows = []
    for level in range(height - 1, -1, -1):
        row = [str(peg[level] if level < len(peg) else "|").rjust(2) + " " for peg in pegs]
        rows.append(" ".join(row).rstrip())
    rows.append(" ".join("---" for _ in pegs))
    return "\n".join(rows)


def describe_move(move: Any) -> str:
    """Move(from_=0, to=2), for a Move or any pair of numbers."""
    if isinstance(move, tuple) and len(move) == 2:
        return f"Move(from_={move[0]!r}, to={move[1]!r})"
    return repr(move)


def describe_moves(moves: Any) -> str:
    """One move per line, in order, and how many there are."""
    if not is_list(moves):
        return repr(moves)
    if len(moves) == 0:
        return "an empty list"
    count = f"({len(moves)} {'move' if len(moves) == 1 else 'moves'})"
    return "\n".join([*(describe_move(move) for move in moves), count])
