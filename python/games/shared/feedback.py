"""What a save changed: the runner keeps a snapshot of the results from
before each reload, and compares it with the one after, so the guide can say
whether the learner's last change made things better or worse."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Union

from games.shared.checks import Progress


@dataclass(frozen=True)
class Snapshot:
    """What the runner remembers about a game's results."""

    #: How many steps from the start pass.
    finished: int
    #: How many checks of the step after those pass.
    passed: int
    #: What the learner's function gave in each of that step's checks.
    results: tuple[str, ...]


def snapshot_of(progress: Progress) -> Snapshot:
    finished = progress.finished
    checks = progress.steps[finished].checks if finished < len(progress.steps) else []
    return Snapshot(finished, sum(result.passed for result in checks), tuple(result.got for result in checks))


# What changed since the last snapshot. Steps count from 0.


@dataclass(frozen=True)
class Passed:
    """Steps before up to, but not including, now pass now."""

    before: int
    now: int


@dataclass(frozen=True)
class Broke:
    """Steps that passed before don't any more: now is the first of them."""

    before: int
    now: int


@dataclass(frozen=True)
class Closer:
    """The same step, with more of its checks passing: now instead of before."""

    before: int
    now: int


@dataclass(frozen=True)
class Further:
    """The same step, with fewer of its checks passing: now instead of before."""

    before: int
    now: int


@dataclass(frozen=True)
class Same:
    """The same step and the same number of checks passing. changed says
    whether any of the function's results is different."""

    passed: int
    changed: bool


Feedback = Union[Passed, Broke, Closer, Further, Same]


def compare(before: Snapshot | None, now: Snapshot, steps: int) -> Feedback | None:
    """What changed from before to now, in a game with this many steps.
    Nothing the first time, and nothing more once every step passes."""
    if before is None:
        return None
    if now.finished > before.finished:
        return Passed(before.finished, now.finished)
    if now.finished < before.finished:
        return Broke(before.finished, now.finished)
    if now.finished == steps:
        return None
    if now.passed > before.passed:
        return Closer(before.passed, now.passed)
    if now.passed < before.passed:
        return Further(before.passed, now.passed)
    return Same(now.passed, now.results != before.results)
