import random
from dataclasses import replace

import pygame
import pytest

from games.maze import game
from games.maze import state as play
from games.maze.drawing import draw_maze, maze_from
from games.maze.mazes import carve_walk, watched, winding_maze
from games.maze.model import CARVE_SECONDS, HOLD_SECONDS, REPEAT_SECONDS, SQUARES, START, Cell
from games.shared import storage

NO_BEST = {"small": None, "medium": None, "large": None}


def ready(size="small", seed=1, **changes):
    state = play.start_round(game, size, dict(NO_BEST), False, 0, random.Random(seed).random)
    return replace(state, **changes) if changes else state


def openings(maze) -> int:
    size = len(maze)
    return sum(1 for row in range(size) for col in range(size) for side in ("right", "down") if not maze[row][col][side])


def test_every_round_carves_a_maze_with_one_way_between_any_two_squares():
    for size in ["small", "medium", "large"]:
        state = ready(size, seed=7)
        squares = SQUARES[size]
        assert openings(state.maze) == squares * squares - 1
        assert len(set(carve_walk(state.maze, random.random))) == squares * squares
        assert game.shortest_way(state.maze, START, Cell(squares - 1, squares - 1))


def test_the_carving_shows_the_same_maze_and_ends_by_itself():
    state = play.start_round(game, "small", dict(NO_BEST), True, 0, random.Random(3).random)
    assert state.status == "carving"
    walk = state.carving.walk
    halfway = play.advance(game, state, CARVE_SECONDS["small"] / 2)
    assert halfway.status == "carving"
    assert halfway.carving.stack[-1] in walk
    # Just before the end, every wall but the last is down.
    almost = play.advance(game, state, CARVE_SECONDS["small"] * 0.999)
    assert openings(almost.carving.maze) >= openings(state.maze) - 1
    done = play.advance(game, almost, 0.1)
    assert done.status == "ready"
    assert done.carving is None


def test_a_key_or_a_click_during_the_carving_only_skips_it():
    state = play.start_round(game, "small", dict(NO_BEST), True, 0, random.Random(3).random)
    assert play.press(game, state, "right").player == START
    assert play.press(game, state, "right").status == "ready"
    assert play.walk_to(game, state, Cell(1, 0)).status == "ready"


def test_walls_and_the_edge_stop_you_with_a_bump():
    state = ready(maze=winding_maze(8))
    assert play.move(game, state, "up").bump.kind == "edge"
    assert play.move(game, state, "down").bump.kind == "wall"
    moved = play.move(game, state, "right")
    assert moved.player == Cell(1, 0)
    assert moved.status == "playing"
    assert moved.steps == 1
    assert moved.trail[0][1]
    assert moved.bump is None
    twice = play.move(game, play.move(game, state, "up"), "up")
    assert twice.bump.count == 2


def test_the_clock_runs_from_the_first_step_to_the_exit():
    state = play.advance(game, ready(), 5)
    assert state.seconds == 0
    state = play.advance(game, play.move(game, state, "right" if not state.maze[0][0]["right"] else "down"), 1.24)
    assert state.seconds == pytest.approx(1.24)


def test_reaching_the_exit_wins_and_keeps_the_best_time():
    # The last row of the winding maze is open all the way to the exit.
    state = ready(maze=winding_maze(8), player=Cell(6, 7), status="playing", seconds=12.34)
    won = play.move(game, state, "right")
    assert won.status == "won"
    assert won.seconds == 12.3
    assert won.is_record
    assert won.best["small"] == 12.3
    slower = play.move(game, replace(state, seconds=20, best=won.best), "right")
    assert not slower.is_record and slower.best["small"] == 12.3
    helped = play.move(game, replace(play.toggle_way(state), seconds=1), "right")
    assert helped.status == "won" and not helped.is_record and helped.best == state.best


def test_holding_a_key_walks_on_and_letting_go_stops():
    state = ready(maze=winding_maze(8))
    state = play.press(game, state, "right")
    assert state.player == Cell(1, 0)
    state = play.advance(game, state, HOLD_SECONDS - 0.01)
    assert state.player == Cell(1, 0)
    state = play.advance(game, state, 0.02)
    assert state.player == Cell(2, 0)
    state = play.advance(game, state, REPEAT_SECONDS)
    assert state.player == Cell(3, 0)
    # A slow frame makes up for three steps at most.
    state = play.advance(game, state, 10)
    assert state.player == Cell(6, 0)
    state = play.release(state, "right")
    assert play.advance(game, state, 1).player == Cell(6, 0)


def test_the_last_key_pressed_wins_and_releasing_it_goes_back_to_the_other():
    state = ready(maze=winding_maze(8))
    state = play.press(game, state, "right")
    state = play.press(game, state, "down")
    assert state.held == ("right", "down")
    state = play.release(state, "down")
    assert state.held == ("right",)
    assert play.release_all(state).held == ()


def test_clicking_steps_only_to_a_square_next_to_you():
    state = ready(maze=winding_maze(8))
    assert play.walk_to(game, state, Cell(1, 0)).player == Cell(1, 0)
    far = play.walk_to(game, state, Cell(3, 3))
    assert far.player == START and far.bump.kind == "far"
    assert play.walk_to(game, state, START) is state


def test_show_way_marks_the_round_as_helped():
    state = play.toggle_way(ready())
    assert state.show_way and state.helped
    assert not play.toggle_way(state).show_way
    assert play.toggle_way(state).helped


def test_a_new_round_keeps_the_best_times():
    state = ready(best={"small": 9.5, "medium": None, "large": None}, round=4)
    following = play.new_round(game, state, "large", False, random.Random(2).random)
    assert following.size == "large"
    assert following.best["small"] == 9.5
    assert following.round == 5
    assert len(following.maze) == 20


def test_a_carving_that_keeps_asking_for_random_numbers_stops_with_a_message():
    class Endless:
        def __getattr__(self, name):
            return getattr(game, name)

        @staticmethod
        def carve_maze(size, random):
            while True:
                random()

    with pytest.raises(RuntimeError, match="more than 256 times"):
        play.start_round(Endless(), "small", dict(NO_BEST), False, 0, random.random)


def test_a_search_that_goes_back_and_forth_forever_stops_with_a_message():
    def endless(maze, start, end):
        queue = [[start]]
        for way in queue:
            for direction in ("up", "right", "down", "left"):
                if game.can_step(maze, way[-1], direction):
                    queue.append([*way, game.neighbor(way[-1], direction)])
        return []

    with pytest.raises(RuntimeError, match="shortest_way looked at the maze"):
        endless(watched(winding_maze(4)), START, Cell(9, 9))
    # The finished search stays well inside the limit, even on the biggest maze.
    maze = ready("large").maze
    assert game.shortest_way(watched(maze), START, Cell(19, 19))


def test_drawings_read_and_write_the_same_maze():
    drawing = draw_maze(winding_maze(3))
    assert draw_maze(maze_from(drawing)) == drawing
    assert drawing.splitlines()[1] == "|           |"


def keys(app, key, scancode=0):
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=key, mod=0, scancode=scancode))
    app.handle_event(pygame.event.Event(pygame.KEYUP, key=key, mod=0, scancode=scancode))


ARROW_KEYS = {"up": pygame.K_UP, "right": pygame.K_RIGHT, "down": pygame.K_DOWN, "left": pygame.K_LEFT}


def test_the_window_plays_a_whole_round_with_the_keyboard_and_the_mouse(tmp_path, monkeypatch):
    from games.maze.app import App

    monkeypatch.setattr(storage, "PATH", tmp_path / "scores.json")
    monkeypatch.setenv("SDL_VIDEODRIVER", "dummy")
    pygame.display.init()
    pygame.font.init()
    surface = pygame.Surface((1040, 760))
    area = pygame.Rect(24, 56, 992, 692)
    app = App(game)
    app.draw(surface, area)
    assert app.state.status == "carving"
    # Space skips the carving.
    keys(app, pygame.K_SPACE)
    assert app.state.status == "ready"

    def frame(seconds=1 / 60):
        app.update(seconds)
        app.draw(surface, area)

    frame()
    # A click on the square next to you steps there; one further away doesn't.
    squares = SQUARES[app.state.size]
    way = game.shortest_way(app.state.maze, START, Cell(squares - 1, squares - 1))
    first = way[1]

    def middle(cell):
        x, y = app.place(cell.col + 0.5, cell.row + 0.5)
        return (round(x), round(y))

    for kind in (pygame.MOUSEBUTTONDOWN, pygame.MOUSEBUTTONUP):
        app.handle_event(pygame.event.Event(kind, pos=middle(Cell(5, 5)), button=1))
    assert app.state.bump.kind == "far"
    for kind in (pygame.MOUSEBUTTONDOWN, pygame.MOUSEBUTTONUP):
        app.handle_event(pygame.event.Event(kind, pos=middle(first), button=1))
    assert app.state.player == first
    frame()
    # The rest with the keys, W A S D and arrows in turn.
    letters = {"up": pygame.K_w, "right": pygame.K_d, "down": pygame.K_s, "left": pygame.K_a}
    for index, cell in enumerate(way[2:]):
        direction = game.direction_to(app.state.player, cell)
        keys(app, (letters if index % 2 else ARROW_KEYS)[direction])
        frame()
    assert app.state.status == "won"
    assert app.state.steps == len(way) - 1
    assert app.state.is_record
    for _ in range(40):
        frame()
    assert app.showing_result()
    assert storage.load("maze.best", None)[app.state.size] == app.state.seconds
    keys(app, pygame.K_RETURN)
    assert app.state.status == "carving"
    assert app.state.round == 1


def test_holding_an_arrow_key_in_the_window_keeps_walking(tmp_path, monkeypatch):
    from games.maze.app import App

    monkeypatch.setattr(storage, "PATH", tmp_path / "scores.json")
    monkeypatch.setenv("SDL_VIDEODRIVER", "dummy")
    pygame.display.init()
    pygame.font.init()
    app = App(game)
    app.state = ready(maze=winding_maze(8))
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_RIGHT, mod=0, scancode=79))
    # The keyboard's own repeats don't add steps.
    for _ in range(5):
        app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_RIGHT, mod=0, scancode=79))
    assert app.state.player == Cell(1, 0)
    for _ in range(30):
        app.update(1 / 60)
    assert app.state.player.col > 2
    app.handle_event(pygame.event.Event(pygame.WINDOWFOCUSLOST))
    where = app.state.player
    for _ in range(30):
        app.update(1 / 60)
    assert app.state.player == where
