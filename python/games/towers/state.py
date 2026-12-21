"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step function takes `rules`: the module
with the step functions.
"""

from __future__ import annotations

from dataclasses import replace
from types import ModuleType
from typing import Any

from games.towers.model import DROP_AT, WATCH_SECONDS, Event, GameState, Move, Pegs, Watch


def three_pegs(pegs: Any) -> Pegs:
    """Three pegs of whole numbers, whatever the functions in game.py made of
    them, so the game can draw them and a learner's function gets three."""
    if not isinstance(pegs, (list, tuple)):
        pegs = []
    fixed = []
    for index in range(3):
        peg = pegs[index] if index < len(pegs) else []
        if not isinstance(peg, (list, tuple)):
            peg = []
        fixed.append([disc for disc in peg if isinstance(disc, int) and not isinstance(disc, bool)])
    return fixed


def copy_pegs(pegs: Pegs) -> Pegs:
    """New lists, so a learner's function that changes them spoils nothing."""
    return [list(peg) for peg in pegs]


def start_game(rules: ModuleType, size: int, best: dict[int, int], round: int = 0) -> GameState:
    return GameState(size, three_pegs(rules.start_pegs(size)), None, 0, best, round=round)


def is_move(value: Any) -> bool:
    """Whether value is a move from one of the three pegs to another."""
    if not isinstance(value, tuple) or len(value) != 2:
        return False
    return all(isinstance(peg, int) and not isinstance(peg, bool) and 0 <= peg <= 2 for peg in value)


def top_of(rules: ModuleType, pegs: Pegs, peg: int) -> int:
    """The top disc of a peg, as the learner's top_disc sees it."""
    disc = rules.top_disc(copy_pegs(pegs)[peg])
    return disc if isinstance(disc, int) else 0


def can_move(rules: ModuleType, pegs: Pegs, from_: int, to: int) -> bool:
    return bool(rules.can_move(copy_pegs(pegs), from_, to))


def is_solved(rules: ModuleType, state: GameState) -> bool:
    return bool(rules.is_solved(copy_pegs(state.pegs), state.size))


def is_over(rules: ModuleType, state: GameState) -> bool:
    """Whether the tower is across, and nothing more is going to move."""
    is_playing = state.watch is not None and state.watch.ending is None
    return not is_playing and is_solved(rules, state)


def try_move(rules: ModuleType, state: GameState, from_: int, to: int, is_dragged: bool) -> GameState:
    pegs = state.pegs
    if not can_move(rules, pegs, from_, to):
        # A clicked disc stays up, to try another peg. A dragged one falls back.
        return replace(state, lifted=None if is_dragged else from_, last=Event("refused", move=Move(from_, to)))
    disc = top_of(rules, pegs, from_)
    after = three_pegs(rules.move(copy_pegs(pegs), from_, to))
    if after == pegs:
        return replace(state, lifted=None, last=Event("put_back", peg=from_))
    moves = state.moves + 1
    size = state.size
    is_record = state.watch is None and bool(rules.is_solved(copy_pegs(after), size)) and moves < state.best.get(size, float("inf"))
    best = {**state.best, size: moves} if is_record else state.best
    return replace(
        state,
        pegs=after,
        lifted=None,
        moves=moves,
        best=best,
        is_record=is_record,
        last=Event("moved", move=Move(from_, to), disc=disc, is_dragged=is_dragged),
    )


def start_watch(rules: ModuleType, state: GameState, plan: Any) -> GameState:
    """A fresh start, on which Watch plays plan: the solver's list of moves."""
    moves = tuple(plan) if isinstance(plan, (list, tuple)) else ()
    fresh = start_game(rules, state.size, state.best, state.round + 1)
    return replace(fresh, watch=Watch(moves, ending="unsolved" if len(moves) == 0 else None))


def advance_watch(rules: ModuleType, state: GameState, seconds: float) -> GameState:
    """Watch, seconds later. Each move takes WATCH_SECONDS: a rest, then the
    disc goes up, and at DROP_AT of the time it comes down on its new peg."""
    watch = state.watch
    if watch is None or watch.is_paused or watch.ending is not None:
        return state
    period = WATCH_SECONDS[state.size]
    after = state
    time = watch.seconds + seconds
    done = watch.done
    ending = None
    # A frame lasts at most 0.1 s, so only one or two things happen in one.
    for _ in range(4):
        if ending is not None:
            break
        planned = watch.plan[done] if done < len(watch.plan) else None
        if after.lifted is None:
            if time < period:
                break
            time -= period
            if not is_move(planned) or not can_move(rules, after.pegs, planned[0], planned[1]):
                ending = "refused"
            else:
                after = replace(after, lifted=planned[0], last=Event("lifted", peg=planned[0]))
        else:
            if time < period * DROP_AT:
                break
            after = replace(try_move(rules, after, planned[0], planned[1], False), lifted=None)
            done += 1
            if done >= len(watch.plan):
                ending = "solved" if is_solved(rules, after) else "unsolved"
    return replace(after, watch=replace(watch, done=done, seconds=time, ending=ending))


def pick(rules: ModuleType, state: GameState, peg: int) -> GameState:
    """A click or key on a peg: lifts its top disc, or drops the lifted disc
    on it. The peg of the lifted disc puts it back."""
    watch = state.watch
    if watch is not None:
        return state if watch.ending is None else replace(state, last=Event("busy"))
    if is_solved(rules, state):
        return state
    lifted = state.lifted
    if lifted is None:
        if top_of(rules, state.pegs, peg) == 0:
            return replace(state, last=Event("empty", peg=peg))
        return replace(state, lifted=peg, last=Event("lifted", peg=peg))
    if peg == lifted:
        return replace(state, lifted=None, last=Event("put_back", peg=peg))
    return try_move(rules, state, lifted, peg, False)


def drop(rules: ModuleType, state: GameState, from_: int, to: int) -> GameState:
    """A disc dragged off peg from_ and let go over peg to."""
    if state.watch is not None or is_solved(rules, state):
        return state
    if from_ == to:
        return replace(state, lifted=None, last=Event("put_back", peg=from_))
    return try_move(rules, state, from_, to, True)


def let_go(state: GameState) -> GameState:
    """Puts the lifted disc back."""
    if state.watch is not None or state.lifted is None:
        return state
    return replace(state, lifted=None, last=Event("put_back", peg=state.lifted))


def restart(rules: ModuleType, state: GameState) -> GameState:
    return start_game(rules, state.size, state.best, state.round + 1)


def new_game(rules: ModuleType, state: GameState, size: int) -> GameState:
    return start_game(rules, size, state.best, state.round + 1)


def watch(rules: ModuleType, state: GameState) -> GameState:
    """Starts again from the beginning, and lets the solver play."""
    return start_watch(rules, state, rules.solve(state.size, 0, 2))


def toggle_pause(state: GameState, pause_only: bool = False) -> GameState:
    """Pauses Watch or lets it go on; with pause_only, only pauses it."""
    watch = state.watch
    if watch is None or watch.ending is not None:
        return state
    is_paused = True if pause_only else not watch.is_paused
    if is_paused == watch.is_paused:
        return state
    return replace(state, watch=replace(watch, is_paused=is_paused))
