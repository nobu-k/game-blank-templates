"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a rule takes `rules`: the module with the step
functions.
"""

from __future__ import annotations

import random as randomness
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.dotsandboxes.drawing import owner_at
from games.dotsandboxes.geometry import on_board
from games.dotsandboxes.model import GameState, Level, Line, Match, Move, Owners, Player, Players


def other_player(player: Player) -> Player:
    return "red" if player == "blue" else "blue"


def new_game(size: int) -> GameState:
    """A board of size x size boxes without lines, and blue to begin."""
    return GameState(size, [], [[None] * size for _ in range(size)], "blue")


def start_match(players: Players, level: Level, size: int) -> Match:
    return Match(players, level, size, new_game(size))


def new_match(match: Match) -> Match:
    return start_match(match.players, match.level, match.size)


def choose_players(match: Match, players: Players) -> Match:
    return start_match(players, match.level, match.size)


def choose_level(match: Match, level: Level) -> Match:
    return start_match(match.players, level, match.size)


def choose_size(match: Match, size: int) -> Match:
    return start_match(match.players, match.level, size)


def count_taken(before: Owners, after: Owners) -> int:
    """How many boxes have an owner in after but had none in before."""
    taken = 0
    for row, owners in enumerate(before):
        for col, owner in enumerate(owners):
            if owner is None and owner_at(after, row, col) is not None:
                taken += 1
    return taken


def draw(rules: ModuleType, match: Match, line: Line) -> Match:
    """The match after the player whose turn it is draws line, or the same
    match if that line can't be drawn now."""
    game = match.game
    if rules.is_over(game) or not on_board(line, game.size):
        return match
    if rules.is_drawn(game.lines, line):
        return match
    after = rules.draw_line(game, line)
    if not isinstance(after, GameState):
        raise TypeError(f"draw_line returned {after!r} instead of a GameState")
    if not isinstance(after.lines, list):
        raise TypeError(f"draw_line returned a GameState whose lines are {after.lines!r} instead of a list")
    move = Move(line, game.turn, count_taken(game.owners, after.owners))
    return replace(match, game=after, moves=match.moves + (move,))


def computer_line(
    rules: ModuleType,
    game: GameState,
    level: Level,
    random: Callable[[], float] = randomness.random,
) -> Line | None:
    """The line the computer draws next, or None if it finds none.

    - Easy: any free line.
    - Medium: a line that takes a box, else one that gives none away (see
      choose_line).
    """
    if level == "medium":
        return rules.choose_line(game, random)
    free = [line for line in rules.all_lines(game.size) if not rules.is_drawn(game.lines, line)]
    return free[int(random() * len(free))] if free else None


def score_of(rules: ModuleType, owners: Owners) -> tuple[int, int]:
    """Blue's and red's number of boxes, from the learner's scores."""
    result = rules.scores(owners)
    blue, red = getattr(result, "blue", None), getattr(result, "red", None)
    if not all(isinstance(count, int) for count in (blue, red)):
        raise TypeError(f"scores returned {result!r} instead of Scores(blue=..., red=...)")
    return blue, red


def winner_of(rules: ModuleType, game: GameState) -> Player | None:
    """The player with more boxes, or None for a draw."""
    blue, red = score_of(rules, game.owners)
    if blue == red:
        return None
    return "blue" if blue > red else "red"


def last_turn(moves: tuple[Move, ...]) -> list[Move]:
    """The moves of the latest turn: the last moves, all by the same player."""
    if not moves:
        return []
    start = len(moves) - 1
    while start > 0 and moves[start - 1].player == moves[-1].player:
        start -= 1
    return list(moves[start:])
