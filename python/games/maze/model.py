"""The shapes of Maze's data, and the numbers that define the game."""

from __future__ import annotations

from dataclasses import dataclass
from typing import NamedTuple


class Cell(NamedTuple):
    """A square of the maze. Column 0 is on the left, row 0 at the top."""

    col: int
    row: int


#: 'up', 'right', 'down' or 'left'.
Direction = str

#: The four directions, clockwise from up. Lists of neighbors keep this order.
DIRECTIONS = ("up", "right", "down", "left")

#: The way back: OPPOSITE["right"] is "left".
OPPOSITE = {"up": "down", "right": "left", "down": "up", "left": "right"}

#: The sides of one square, True where it has a wall, such as
#: {"up": True, "right": False, "down": True, "left": True}. A wall between two
#: squares belongs to both: it's the "right" of the one on the left and the
#: "left" of the one on the right.
Walls = dict[str, bool]

#: The squares row by row from the top, each row from left to right, so the
#: square in column col of row row is maze[row][col]. A maze has as many rows
#: as columns.
Maze = list[list[Walls]]

#: One True or False for each square, also as visited[row][col].
Visited = list[list[bool]]

#: Where every round starts: the top-left square. The exit is the bottom-right one.
START = Cell(0, 0)

SIZES = ("small", "medium", "large")
SIZE_NAMES = {"small": "Small", "medium": "Medium", "large": "Large"}

#: How many squares wide, and high, a maze of each size is.
SQUARES = {"small": 8, "medium": 14, "large": 20}

#: About how long the carving of a new maze takes to watch, in seconds.
CARVE_SECONDS = {"small": 1.0, "medium": 1.5, "large": 2.0}

#: While an arrow key is held: seconds before the second step, and between the ones after it.
HOLD_SECONDS = 0.22
REPEAT_SECONDS = 0.085

#: The fastest time for each size in seconds, or None before the first win.
BestTimes = dict[str, float | None]


@dataclass(frozen=True)
class Bump:
    """What kept the last move from happening."""

    #: 'wall', 'edge', or 'far' for a click on a square that isn't next to you.
    kind: str
    direction: str | None
    #: Counts the bumps, so the marker shakes again for each one.
    count: int


@dataclass(frozen=True)
class Carving:
    """A maze being carved, as the screen shows it."""

    #: Every square the digger goes to in turn, going back included.
    walk: tuple[Cell, ...]
    #: How far along the walk the digger is; a fraction between two squares.
    shown: float
    #: Squares per second.
    speed: float
    #: The maze so far, with the walls behind the digger knocked down.
    maze: Maze
    carved: Visited
    #: The squares from the start to the digger, the way it can go back.
    stack: tuple[Cell, ...]


@dataclass(frozen=True)
class GameState:
    size: str
    maze: Maze
    #: Where you are.
    player: Cell
    #: Every square you've been to this round.
    trail: Visited
    steps: int
    #: Seconds since your first step.
    seconds: float
    #: 'carving' (a new maze is being carved, and you watch), 'ready' (waiting
    #: for your first step, which starts the clock), 'playing' or 'won'.
    status: str
    carving: Carving | None
    #: Arrow keys held down, the last one pressed last. You walk its way.
    held: tuple[str, ...]
    #: Counts up to the next step taken by holding a key, which comes at REPEAT_SECONDS.
    hold_wait: float
    show_way: bool
    #: Whether Show way was on at some point this round. Then its time can't be a best.
    helped: bool
    best: BestTimes
    #: Whether this round ended with a new best time.
    is_record: bool
    bump: Bump | None
    #: Counts the rounds, so the screen knows when a new maze starts.
    round: int
