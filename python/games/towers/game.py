"""The logic of Towers as small functions, in the order in which the
exercises in learn/towers/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

from games.towers.model import Move, Peg, Pegs


def start_pegs(size: int) -> Pegs:
    """The pegs at the start: all discs on the left peg, largest at the bottom."""
    tower = []
    for disc in range(size, 0, -1):
        tower.append(disc)
    return [tower, [], []]


def top_disc(peg: Peg) -> int:
    """The disc on top of peg, or 0 when the peg is empty."""
    if len(peg) == 0:
        return 0
    return peg[-1]


def move(pegs: Pegs, from_: int, to: int) -> Pegs:
    """New pegs, with the top disc of peg from_ moved on top of peg to."""
    moved = [list(peg) for peg in pegs]
    if len(moved[from_]) > 0:
        disc = moved[from_].pop()
        moved[to].append(disc)
    return moved


def can_move(pegs: Pegs, from_: int, to: int) -> bool:
    """Whether the top disc of peg from_ may go on peg to: onto an empty peg,
    or onto a larger disc."""
    disc = top_disc(pegs[from_])
    below = top_disc(pegs[to])
    if disc == 0:
        return False
    return below == 0 or disc < below


def is_solved(pegs: Pegs, size: int) -> bool:
    """Whether all size discs are on the right peg."""
    return len(pegs[2]) == size


def fewest_moves(size: int) -> int:
    """The fewest moves that take a tower of size discs to another peg."""
    return 2**size - 1


def spare_of(from_: int, to: int) -> int:
    """The peg that is neither from_ nor to."""
    return 3 - from_ - to


def solve(size: int, from_: int, to: int) -> list[Move]:
    """The moves that take a tower of size discs from peg from_ to peg to."""
    if size == 0:
        return []
    spare = spare_of(from_, to)
    before = solve(size - 1, from_, spare)
    after = solve(size - 1, spare, to)
    return before + [Move(from_, to)] + after


def rating(moves: int, size: int) -> str:
    """A word or two about a game that got the tower across in moves moves."""
    fewest = fewest_moves(size)
    if moves <= fewest:
        return "Perfect!"
    if moves <= fewest * 1.5:
        return "Very good"
    if moves <= fewest * 2:
        return "Good"
    return "Solved"
