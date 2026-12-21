"""The shapes of Sea Battle's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, NamedTuple

#: The grid has SIZE columns and SIZE rows.
SIZE = 10

#: How long each ship of a fleet is, in the order they're placed.
FLEET: tuple[int, ...] = (5, 4, 3, 3, 2)

#: What the ships are called, in the same order as FLEET.
SHIP_NAMES: tuple[str, ...] = ("carrier", "cruiser", "frigate", "submarine", "patrol boat")


class Cell(NamedTuple):
    """A square of a grid. Column 0 is on the left, row 0 at the top."""

    col: int
    row: int


#: An "across" ship goes right from its start, a "down" ship downwards.
Direction = Literal["across", "down"]
DIRECTIONS: tuple[Direction, ...] = ("across", "down")


class Ship(NamedTuple):
    #: The square at its left end, or at its top end if it goes down.
    start: Cell
    #: How many squares long it is.
    length: int
    direction: Direction


#: The ships of one side, in the order of FLEET.
Fleet = list[Ship]

#: What a shot found: nothing, a ship, or the last square of a ship.
ShotResult = Literal["miss", "hit", "sunk"]

#: Easy fires at random. Hard hunts around its hits.
Level = Literal["easy", "hard"]
LEVELS: tuple[Level, ...] = ("easy", "hard")


@dataclass(frozen=True)
class Score:
    """How many games you won and lost."""

    wins: int = 0
    losses: int = 0


#: A score for each level.
Tally = dict[Level, Score]

#: First you place your fleet, then the battle begins.
Phase = Literal["placing", "battle"]

#: Who fires next, or who won.
Side = Literal["player", "computer"]


@dataclass(frozen=True)
class GameState:
    level: Level
    tally: Tally
    phase: Phase
    #: Which way the next ship you place points.
    direction: Direction
    #: Your ships: the ones placed so far, while placing.
    player_fleet: tuple[Ship, ...]
    computer_fleet: tuple[Ship, ...]
    #: The squares you fired at on the computer's grid, oldest first.
    player_shots: tuple[Cell, ...]
    #: The squares the computer fired at on your grid, oldest first.
    computer_shots: tuple[Cell, ...]
