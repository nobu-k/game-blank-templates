"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a step takes rules: the module with the step
functions, game.py or the learner's.
"""

from __future__ import annotations

import math
import random
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.maze.mazes import carve_walk, closed_maze, is_on_maze
from games.maze.model import (
    CARVE_SECONDS,
    DIRECTIONS,
    HOLD_SECONDS,
    REPEAT_SECONDS,
    SQUARES,
    START,
    BestTimes,
    Bump,
    Carving,
    Cell,
    GameState,
    Maze,
    Visited,
)


def for_carving(random: Callable[[], float], squares: int) -> Callable[[], float]:
    """random for a carving. A carving needs one number for each square, so a
    learner's carving that keeps asking stops with an error, rather than
    freezing the window."""
    limit = 4 * squares * squares
    calls = 0

    def limited() -> float:
        nonlocal calls
        calls += 1
        if calls > limit:
            raise RuntimeError(
                f"carve_maze called random() more than {limit} times for {squares * squares} squares. "
                "Does it mark every square it carves to as visited?"
            )
        return random()

    return limited


def as_cell(value, name: str) -> Cell:
    """A step's answer as a Cell: (col, row) pairs are fine too."""
    if isinstance(value, tuple) and len(value) == 2 and all(isinstance(n, int) and not isinstance(n, bool) for n in value):
        return Cell(*value)
    raise TypeError(f"{name} gave {value!r}, not a Cell")


def as_maze(value, squares: int) -> Maze:
    """What carve_maze gave, if it can be drawn and walked."""
    if not isinstance(value, list) or not all(isinstance(row, list) for row in value):
        raise TypeError(f"carve_maze({squares}, random) gave {value!r}, not a maze. Does it return the maze?")
    return value


def nothing_visited(size: int) -> Visited:
    return [[False] * size for _ in range(size)]


def visit(visited: Visited, cell: Cell) -> Visited:
    """visited with cell visited too."""
    col, row = cell
    if not (0 <= row < len(visited) and 0 <= col < len(visited[row])) or visited[row][col]:
        return visited
    return [[each or index == col for index, each in enumerate(squares)] if number == row else squares for number, squares in enumerate(visited)]


def start_carving(size: str, maze: Maze, random: Callable[[], float]) -> Carving | None:
    walk = carve_walk(maze, random)
    if len(walk) < 2:
        return None
    squares = SQUARES[size]
    return Carving(
        walk=tuple(walk),
        shown=0.0,
        speed=(len(walk) - 1) / CARVE_SECONDS[size],
        maze=closed_maze(squares),
        carved=visit(nothing_visited(squares), START),
        stack=(START,),
    )


def start_round(
    rules: ModuleType,
    size: str,
    best: BestTimes,
    animate: bool = True,
    round: int = 0,
    random: Callable[[], float] = random.random,
) -> GameState:
    squares = SQUARES[size]
    maze = as_maze(rules.carve_maze(squares, for_carving(random, squares)), squares)
    carving = start_carving(size, maze, random) if animate else None
    return GameState(
        size=size,
        maze=maze,
        player=START,
        trail=visit(nothing_visited(squares), START),
        steps=0,
        seconds=0.0,
        status="carving" if carving else "ready",
        carving=carving,
        held=(),
        hold_wait=0.0,
        show_way=False,
        helped=False,
        best=best,
        is_record=False,
        bump=None,
        round=round,
    )


def finish_carving(state: GameState) -> GameState:
    if state.status != "carving":
        return state
    return replace(state, status="ready", carving=None)


def carve(rules: ModuleType, state: GameState, seconds: float) -> GameState:
    """The carving seconds further on: the digger moves, and knocks down walls."""
    carving = state.carving
    if carving is None:
        return finish_carving(state)
    walk = carving.walk
    shown = min(carving.shown + max(0.0, seconds) * carving.speed, len(walk) - 1)
    maze, carved, stack = carving.maze, carving.carved, carving.stack
    for index in range(math.floor(carving.shown) + 1, math.floor(shown) + 1):
        cell = walk[index]
        if is_on_maze(carved, cell) and carved[cell.row][cell.col]:
            # Back one square, to where there is more to dig.
            stack = stack[:-1]
        elif stack:
            maze = rules.remove_wall(maze, stack[-1], cell)
            carved = visit(carved, cell)
            stack = (*stack, cell)
    if shown >= len(walk) - 1:
        return finish_carving(state)
    return replace(state, carving=replace(carving, shown=shown, maze=maze, carved=carved, stack=stack))


def bumped(state: GameState, kind: str, direction: str | None = None) -> GameState:
    count = (state.bump.count if state.bump else 0) + 1
    return replace(state, bump=Bump(kind, direction, count))


def win(state: GameState) -> GameState:
    squares = SQUARES[state.size]
    seconds = math.floor(state.seconds * 10 + 0.5) / 10
    best = state.best.get(state.size)
    # Only the real exit counts, whatever a step in learning mode says.
    is_real_exit = state.player == Cell(squares - 1, squares - 1)
    is_record = is_real_exit and not state.helped and (best is None or seconds < best)
    return replace(
        state,
        status="won",
        seconds=seconds,
        held=(),
        show_way=False,
        is_record=is_record,
        best={**state.best, state.size: seconds} if is_record else state.best,
    )


def is_walking(state: GameState) -> bool:
    return state.status in ("ready", "playing")


def move(rules: ModuleType, state: GameState, direction: str) -> GameState:
    """One step in direction, unless a wall or the edge is in the way."""
    if not is_walking(state):
        return state
    maze, player = state.maze, state.player
    squares = SQUARES[state.size]
    following = as_cell(rules.neighbor(player, direction), "neighbor")
    if following == player:
        return state
    if not rules.is_inside(following, squares):
        return bumped(state, "edge", direction)
    if is_on_maze(maze, player) and not rules.can_step(maze, player, direction):
        return bumped(state, "wall", direction)
    moved = replace(
        state,
        player=following,
        trail=visit(state.trail, following),
        steps=state.steps + 1,
        status="playing",
        bump=None,
    )
    return win(moved) if rules.is_at_exit(following, squares) else moved


def advance(rules: ModuleType, state: GameState, passed: float) -> GameState:
    """The game seconds later: the carving goes on, the clock runs, and a held key walks."""
    seconds = max(0.0, passed)
    following = carve(rules, state, seconds) if state.status == "carving" else state
    if following.status == "playing":
        following = replace(following, seconds=following.seconds + seconds)
    direction = following.held[-1] if following.held else None
    if direction is None or not is_walking(following):
        return following
    wait = following.hold_wait + seconds
    # A slow frame can make up for a few steps, but no more.
    for _ in range(3):
        if wait < REPEAT_SECONDS:
            break
        wait -= REPEAT_SECONDS
        following = move(rules, following, direction)
    if following.status == "won":
        return following
    return replace(following, hold_wait=min(wait, REPEAT_SECONDS))


def press(rules: ModuleType, state: GameState, direction: str) -> GameState:
    """An arrow key goes down: one step now, and more while it stays down."""
    # The first key during the carving only skips it.
    if state.status == "carving":
        return finish_carving(state)
    moved = move(rules, state, direction)
    if not is_walking(moved):
        return moved
    held = (*[each for each in state.held if each != direction], direction)
    # The next step comes HOLD_SECONDS later, and then every REPEAT_SECONDS.
    return replace(moved, held=held, hold_wait=REPEAT_SECONDS - HOLD_SECONDS)


def release(state: GameState, direction: str) -> GameState:
    if direction not in state.held:
        return state
    return replace(state, held=tuple(each for each in state.held if each != direction))


def release_all(state: GameState) -> GameState:
    """Lets go of every key, for when the window loses the focus."""
    return state if not state.held else replace(state, held=())


def step(rules: ModuleType, state: GameState, direction: str) -> GameState:
    """One step, from a drag on the maze."""
    if state.status == "carving":
        return finish_carving(state)
    return move(rules, state, direction)


def walk_to(rules: ModuleType, state: GameState, cell: Cell) -> GameState:
    """A click on a square."""
    if state.status == "carving":
        return finish_carving(state)
    if not is_walking(state) or cell == state.player:
        return state
    direction = rules.direction_to(state.player, cell)
    if direction is None:
        return bumped(state, "far")
    return move(rules, state, direction)


def skip(state: GameState) -> GameState:
    """Shows the new maze at once, without the rest of its carving."""
    return finish_carving(state)


def toggle_way(state: GameState) -> GameState:
    if not is_walking(state):
        return state
    return replace(state, show_way=not state.show_way, helped=True, bump=None)


def new_round(rules: ModuleType, state: GameState, size: str, animate: bool = True, random: Callable[[], float] = random.random) -> GameState:
    return start_round(rules, size, state.best, animate, state.round + 1, random)


def openings(rules: ModuleType, state: GameState) -> list[str]:
    """The sides of your square that lead to a square you haven't been to."""
    if not is_walking(state) or not is_on_maze(state.maze, state.player):
        return []
    found = []
    for cell in rules.unvisited_neighbors(state.player, state.trail, SQUARES[state.size]):
        direction = rules.direction_to(state.player, as_cell(cell, "unvisited_neighbors"))
        if direction in DIRECTIONS and direction not in found and rules.can_step(state.maze, state.player, direction):
            found.append(direction)
    return found


def is_dead_end(rules: ModuleType, state: GameState) -> bool:
    if not is_walking(state) or not is_on_maze(state.maze, state.player) or state.player == START:
        return False
    return sum(1 for direction in DIRECTIONS if rules.can_step(state.maze, state.player, direction)) == 1
