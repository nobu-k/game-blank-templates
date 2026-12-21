"""The shapes of Mancala's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, NamedTuple

#: Pits on each side of the board.
PITS = 6

#: Stones in every pit at the start.
START_STONES = 4

#: Green sits at the bottom and begins. With 1 player, you are green.
Player = Literal["green", "purple"]
PLAYERS: tuple[Player, ...] = ("green", "purple")

#: How many stones lie in each pit and store, by number. Stones go round
#: counter-clockwise, so the numbers do too:
#:
#:         12  11  10   9   8   7      purple's pits
#:     13                           6
#:          0   1   2   3   4   5      green's pits
#:
#: 6 is green's store, on the right, and 13 is purple's, on the left.
Board = list[int]


class Sowing(NamedTuple):
    """A board after sowing, and the pit or store where the last stone landed."""

    board: Board
    last: int


Level = Literal["easy", "medium"]
LEVELS: tuple[Level, ...] = ("easy", "medium")

#: 1: you play green against the computer. 2: two people take turns.
Players = Literal[1, 2]


@dataclass(frozen=True)
class GameState:
    """One game in play."""

    board: Board
    #: Whose turn it is.
    turn: Player


@dataclass(frozen=True)
class Move:
    """What one move did, for the line under the board."""

    player: Player
    #: The pit the stones came from.
    pit: int
    #: How many stones were sown.
    stones: int
    #: Where the last stone landed.
    last: int
    #: The player sows again.
    again: bool
    #: Stones that a capture put in the player's store.
    captured: int
    #: Stones left in the pits that went to the stores when the game ended.
    swept: int


#: What a picture of a move shows: the stones picked up, one dropped, a
#: capture, or the stones left swept into the stores at the end.
FrameKind = Literal["pick", "drop", "capture", "sweep"]


@dataclass(frozen=True)
class Frame:
    """One picture of a move being played."""

    kind: FrameKind
    board: Board
    #: Where the hand is: the pit picked, or where the latest stone landed.
    hand: int
    #: Stones still in the hand.
    holding: int
    #: The pits that a capture or a sweep empties.
    taken: tuple[int, ...]


@dataclass(frozen=True)
class Match:
    """What the window keeps track of: the options, the game, and how it got there."""

    players: Players
    level: Level
    game: GameState
    last_move: Move | None
    #: The pictures of the latest move, played one after the other.
    frames: tuple[Frame, ...]
    #: The picture showing now. Once it reaches len(frames), the move is shown.
    frame: int
