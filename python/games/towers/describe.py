"""The line under the board: what just happened, or what to do."""

from __future__ import annotations

from types import ModuleType

from games.towers import state as play
from games.towers.model import PEG_NAMES, GameState


def name(peg: int | None) -> str:
    return f"the {PEG_NAMES[peg] if peg is not None and 0 <= peg < 3 else 'missing'} peg"


def count(amount: int, noun: str) -> str:
    return f"{amount} {noun}{'' if amount == 1 else 's'}"


def name_pegs(pegs: list[int]) -> str:
    """Such as "the middle peg", or "the middle or the right peg"."""
    return f"the {' or the '.join(PEG_NAMES[peg] for peg in pegs)} peg"


def describe_watch(rules: ModuleType, state: GameState) -> str:
    """What Watch is doing, or how it ended."""
    watch = state.watch
    assert watch is not None
    total = len(watch.plan)
    planned = watch.plan[watch.done] if watch.done < total else None
    if watch.ending == "solved":
        return f"The solver moved the whole tower in {count(state.moves, 'move')}."
    if watch.ending == "unsolved":
        if total == 0:
            return "The solver's plan has no moves in it."
        return f"The solver's plan ran out after {count(total, 'move')}, before the whole tower was on the right peg."
    if watch.ending == "refused":
        if not play.is_move(planned):
            return f"Move {watch.done + 1} of the solver's plan isn't a move from one peg to another, so Watch stops there."
        return f"Move {watch.done + 1} of the solver's plan, from {name(planned[0])} to {name(planned[1])}, isn't allowed, so Watch stops there."
    if watch.is_paused:
        return f"Paused after move {watch.done} of {total}. Press Resume, or P, to go on."
    last = state.last
    if state.lifted is not None and play.is_move(planned):
        disc = play.top_of(rules, state.pegs, state.lifted)
        return f"Move {watch.done + 1} of {total}: disc {disc} from {name(planned[0])} to {name(planned[1])}."
    if last is not None and last.kind == "moved" and last.move is not None:
        return f"Move {watch.done} of {total}: disc {last.disc} from {name(last.move.from_)} to {name(last.move.to)}."
    return f"The solver's plan has {count(total, 'move')}. Watch!"


def describe_state(rules: ModuleType, state: GameState) -> str:
    last = state.last
    if last is not None and last.kind == "busy":
        return "That was the solver's game. Press Restart to play your own."
    if state.watch is not None:
        return describe_watch(rules, state)
    if play.is_over(rules, state):
        return f"The whole tower is on the right peg, after {count(state.moves, 'move')}."

    pegs = state.pegs
    lifted = state.lifted
    kind = last.kind if last is not None else None
    if kind == "refused" and last.move is not None:
        disc = play.top_of(rules, pegs, last.move.from_)
        below = play.top_of(rules, pegs, last.move.to)
        if below > 0:
            return f"Disc {disc} can't go on disc {below}: only on a larger disc, or on an empty peg."
        return f"Disc {disc} can't go on {name(last.move.to)}."
    if kind == "lifted" and lifted is not None:
        disc = play.top_of(rules, pegs, lifted)
        targets = [peg for peg in range(3) if peg != lifted and play.can_move(rules, pegs, lifted, peg)]
        if not targets:
            return f"Disc {disc} is up, but it can't go anywhere. Put it back on {name(lifted)}."
        return f"Disc {disc} is up. It can go on {name_pegs(targets)}."
    if kind == "moved" and last.move is not None:
        return f"Disc {last.disc} went from {name(last.move.from_)} to {name(last.move.to)}."
    if kind == "put_back":
        return f"Disc {play.top_of(rules, pegs, last.peg)} is back down on {name(last.peg)}."
    if kind == "empty":
        return f"{name(last.peg).capitalize()} is empty: there's no disc to lift."
    return "Move the tower to the right peg, never a disc on a smaller one. Click a peg, or press 1, 2 or 3, to lift its top disc."
