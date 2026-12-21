"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step function takes `rules`: the module with
the step functions. The game is one GameState, moved on by advance() with the
seconds that passed: no timers start or stop anything.
"""

from __future__ import annotations

import math
import random as random_module
from dataclasses import replace
from types import ModuleType
from typing import Callable, NamedTuple

from games.echo.model import FLASH_SECONDS, ROUND_PAUSE, START_PAUSE, Flash, GameState, Pad


class Light(NamedTuple):
    """The pad that is lit now."""

    pad: Pad
    #: Changes each time a pad lights up, so the window knows when to start its tone.
    key: tuple


def start_game(best: int, game: int = 0) -> GameState:
    """A game that waits for Start."""
    return GameState(
        sequence=(),
        presses=(),
        status="ready",
        clock=0.0,
        flash=None,
        score=0,
        best=best,
        is_record=False,
        press_count=0,
        game=game,
    )


def extended(rules: ModuleType, sequence: tuple[Pad, ...], random: Callable[[], float]) -> tuple[Pad, ...]:
    """The sequence with one more pad. The learner's function gets a copy, so
    it can't change the game's own."""
    result = rules.extend_sequence(list(sequence), random)
    if not isinstance(result, (list, tuple)):
        raise TypeError(f"extend_sequence returned {result!r}, not a list of pads")
    return tuple(result)


def new_game(rules: ModuleType, state: GameState, random: Callable[[], float] = random_module.random) -> GameState:
    """A new game, about to show its first pad."""
    return replace(
        start_game(state.best, state.game + 1),
        sequence=extended(rules, (), random),
        status="showing",
        clock=-START_PAUSE,
    )


def playback_speed(rules: ModuleType, state: GameState) -> float:
    """Pads a second in this round's playback."""
    speed = rules.speed_for(len(state.sequence))
    # Anything but a number above 0 would make the playback last forever.
    if isinstance(speed, (int, float)) and not isinstance(speed, bool) and 0 < speed < math.inf:
        return speed
    return 1


def playback_seconds(rules: ModuleType, state: GameState) -> float:
    """How long this round's playback lasts, in seconds."""
    return len(state.sequence) / playback_speed(rules, state)


def light(rules: ModuleType, state: GameState) -> Light | None:
    """The pad that is lit now, if any."""
    if state.status in ("paused", "over"):
        return None
    if state.flash:
        return Light(state.flash.pad, ("press", state.press_count))
    if state.status != "showing" or state.clock < 0:
        return None
    speed = playback_speed(rules, state)
    pad = rules.lit_pad_at(list(state.sequence), state.clock, speed)
    if pad is None:
        return None
    turn = math.floor(state.clock * speed)
    return Light(pad, ("game", state.game, len(state.sequence), turn))


def is_moving(state: GameState) -> bool:
    """Whether time changes anything now, so the clock has to keep going."""
    if state.status in ("paused", "over"):
        return False
    return state.status == "showing" or state.flash is not None


def expected_pad(state: GameState) -> Pad | None:
    """The pad that should have been pressed instead of the last one."""
    place = len(state.presses) - 1
    return state.sequence[place] if 0 <= place < len(state.sequence) else None


def end_game(rules: ModuleType, state: GameState) -> GameState:
    best = rules.best_after(state.best, state.score)
    if not isinstance(best, (int, float)) or isinstance(best, bool):
        raise TypeError(f"best_after returned {best!r}, not a number")
    return replace(state, status="over", flash=None, best=best, is_record=best > state.best)


def is_correct(rules: ModuleType, sequence: tuple[Pad, ...], presses: tuple[Pad, ...]) -> bool:
    """rules.is_correct_so_far, for a press past the end of the sequence too.
    Such a press is never right, but a loop that reads sequence[i] for each
    press would stop with an IndexError there. (That only happens while
    is_round_complete still never ends a round.)"""
    try:
        return bool(rules.is_correct_so_far(list(sequence), list(presses)))
    except IndexError:
        if len(presses) > len(sequence):
            return False
        raise


def press(rules: ModuleType, state: GameState, pad: Pad, random: Callable[[], float] = random_module.random) -> GameState:
    """Presses pad. While the game waits for Start, that only plays the pad.
    During the player's turn, a wrong pad ends the game, and the last right one
    starts the next round, with one more pad."""
    if state.status not in ("ready", "repeating"):
        return state
    pressed = replace(state, flash=Flash(pad, FLASH_SECONDS), press_count=state.press_count + 1)
    if state.status == "ready":
        return pressed

    presses = (*state.presses, pad)
    if not is_correct(rules, state.sequence, presses):
        return end_game(rules, replace(pressed, presses=presses))
    if not rules.is_round_complete(list(state.sequence), list(presses)):
        return replace(pressed, presses=presses)
    return replace(
        pressed,
        presses=presses,
        score=len(state.sequence),
        sequence=extended(rules, state.sequence, random),
        status="showing",
        clock=-ROUND_PAUSE,
    )


def advance(rules: ModuleType, state: GameState, seconds: float) -> GameState:
    """The game seconds later: the playback goes on, and presses fade."""
    if not is_moving(state):
        return state
    following = state
    if state.flash:
        left = state.flash.seconds - seconds
        following = replace(following, flash=replace(state.flash, seconds=left) if left > 0 else None)
    if state.status == "showing":
        clock = state.clock + seconds
        if clock >= playback_seconds(rules, state):
            following = replace(following, status="repeating", presses=(), clock=0.0)
        else:
            following = replace(following, clock=clock)
    return following


def toggle_pause(state: GameState) -> GameState:
    """Pauses the playback or the player's turn, or goes on after a pause."""
    if state.status in ("showing", "repeating"):
        return replace(state, status="paused", flash=None)
    if state.status == "paused":
        return resume(state)
    return state


def pause(state: GameState) -> GameState:
    """Pauses the playback, for when the window goes out of sight."""
    return replace(state, status="paused", flash=None) if state.status == "showing" else state


def resume(state: GameState) -> GameState:
    """Goes on after a pause. The playback starts again from its first pad, so
    no pad is missed, and the presses so far are forgotten."""
    return replace(state, status="showing", presses=(), clock=-START_PAUSE)
