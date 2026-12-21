import os
import random

import pytest

from games.nonogram import game
from games.nonogram import state as play
from games.nonogram.grids import draw, grid_from
from games.nonogram.model import MAX_SECONDS, SIZES, Cell, Clues
from games.nonogram.pictures import PICTURES
from games.nonogram.solver import solve_by_lines

HEART = PICTURES[5][0].grid


def playing(drawing: str, clues: Clues, best=None):
    """A puzzle with these clues, its grid drawn as in grids.py."""
    start = play.start_game(game, 5, "picture", 1, best or {})
    grid = grid_from(drawing)
    return play.GameState(**{**start.__dict__, "size": len(grid), "grid": grid, "clues": clues})


def fill_all(state, cells, now=1.0):
    """Clicks each cell once with the fill tool."""
    for cell in cells:
        state = play.release(game, play.press(game, state, cell, "fill", now), now)
    return state


# The pictures


def all_pictures():
    for size in SIZES:
        for number, picture in enumerate(PICTURES[size]):
            yield pytest.param(size, picture, id=f"{size}-{number}-{picture.name}")


@pytest.mark.parametrize(("size", "picture"), list(all_pictures()))
def test_every_picture_has_one_answer_that_line_logic_finds(size, picture):
    assert len(picture.grid) == size and all(len(line) == size for line in picture.grid)
    assert {mark for line in picture.grid for mark in line} <= {"filled", "empty"}
    assert solve_by_lines(play.clues_for(game, picture.grid), size) == picture.grid


@pytest.mark.parametrize("size", SIZES)
def test_every_size_has_several_different_pictures(size):
    assert len(PICTURES[size]) >= 5
    assert len({picture.name for picture in PICTURES[size]}) == len(PICTURES[size])
    assert len({draw(picture.grid) for picture in PICTURES[size]}) == len(PICTURES[size])


def test_the_solver_gives_up_on_puzzles_that_need_guessing_or_cant_be_solved():
    diagonal = Clues(rows=[[1], [1]], columns=[[1], [1]])
    assert solve_by_lines(diagonal, 2) is None
    assert solve_by_lines(Clues(rows=[[3], []], columns=[[1], [1]]), 2) is None
    assert solve_by_lines(Clues(rows=[[2], [1]], columns=[[2], [1]]), 2) == grid_from("# #\n# .")
    # Clues that aren't lists of numbers above 0 can't be placed.
    assert solve_by_lines(Clues(rows=[[0], None], columns=[[], []]), 2) is None


def test_clues_come_from_the_runs_of_each_row_and_column():
    clues = play.clues_for(game, HEART)
    assert clues.rows == [[1, 1], [5], [5], [3], [1]]
    assert clues.columns == [[2], [4], [4], [4], [2]]


def test_a_random_puzzle_needs_no_guessing_and_the_same_seed_gives_the_same_one():
    for seed in range(5):
        for size in SIZES:
            picture = play.random_puzzle(game, size, random.Random(seed).random)
            assert len(picture) == size
            assert solve_by_lines(play.clues_for(game, picture), size) == picture
    first = play.start_game(game, 10, "random", 7, {})
    again = play.start_game(game, 10, "random", 7, {})
    assert first.clues == again.clues and first.color == again.color
    assert first.name is None and first.number is None


# Strokes


def test_paint_marks_only_the_cells_that_held_the_first_mark():
    grid = grid_from("# . x .")
    assert draw(play.paint(grid, game.paint_line(Cell(0, 0), Cell(3, 0)), "empty", "filled")) == "# # x #"
    assert draw(play.paint(grid, [Cell(0, 0), Cell(2, 0)], "filled", "crossed")) == "x . x ."


def test_the_tools_go_round_or_cross_out():
    assert [play.mark_for(game, "fill", mark) for mark in ("empty", "filled", "crossed")] == ["filled", "crossed", "empty"]
    assert [play.mark_for(game, "cross", mark) for mark in ("empty", "filled", "crossed")] == ["crossed", "crossed", "empty"]


def test_a_drag_paints_a_straight_line_and_undo_takes_it_back_in_one_go():
    start = play.start_game(game, 5, "picture", 3, {})
    state = play.press(game, start, Cell(1, 1), "fill", 2.0)
    assert state.started_at == 2.0
    state = play.drag(game, state, Cell(3, 2))
    assert draw(state.grid).splitlines()[1] == ". # # # ."
    # Going further down than sideways turns the line into a column.
    state = play.drag(game, state, Cell(2, 4))
    assert [line[1] for line in state.grid] == ["empty", "filled", "filled", "filled", "filled"]
    assert draw(state.grid).splitlines()[1] == ". # . . ."
    state = play.release(game, state, 3.0)
    assert state.stroke is None and len(state.past) == 1
    assert play.undo(state).grid == start.grid
    assert play.undo(state).past == ()


def test_a_stroke_from_a_filled_square_clears_only_filled_squares():
    state = fill_all(play.start_game(game, 5, "picture", 3, {}), [Cell(0, 0), Cell(2, 0)])
    state = play.release(game, play.press(game, state, Cell(4, 0), "cross", 1.0), 1.0)
    state = play.drag(game, play.press(game, state, Cell(0, 0), "fill", 1.0), Cell(4, 0))
    assert draw(state.grid).splitlines()[0] == "x . x . x"


def test_a_stroke_that_changes_nothing_leaves_nothing_to_undo():
    start = play.start_game(game, 5, "picture", 3, {})
    state = play.press(game, start, Cell(0, 0), "fill", 1.0)
    state = play.drag(game, state, Cell(0, 0))
    state = play.drag(game, state, Cell(3, 0))
    state = play.drag(game, state, Cell(0, 0))
    # Back where it began, the stroke still filled its first square.
    assert draw(state.grid).splitlines()[0] == "# . . . ."
    # A cross on a cross takes it away; the same again brings it back.
    crossed = fill_all(start, [])
    crossed = play.release(game, play.press(game, crossed, Cell(0, 0), "cross", 1.0), 1.0)
    assert len(crossed.past) == 1
    assert play.release(game, play.drag(game, play.press(game, crossed, Cell(0, 0), "cross", 1.0), Cell(0, 0)), 1.0).grid == start.grid


def test_clear_empties_the_grid_and_can_be_undone():
    state = fill_all(play.start_game(game, 5, "picture", 3, {}), [Cell(1, 1)])
    cleared = play.clear(state)
    assert cleared.grid == play.empty_grid(5)
    assert play.clear(cleared) is cleared
    assert play.undo(cleared).grid == state.grid


# Solving


def test_solving_stops_the_clock_and_keeps_the_best_time():
    clues = play.clues_for(game, grid_from(". #\n# #"))
    start = playing(". .\n. .", clues)
    state = fill_all(start, [Cell(1, 0), Cell(0, 1)], now=3.0)
    assert state.ended_at is None
    state = play.release(game, play.press(game, state, Cell(1, 1), "fill", 70.9), 70.9)
    assert state.ended_at == 70.9
    assert state.is_record and state.best == {2: 67}
    # Nothing happens after the end.
    assert play.press(game, state, Cell(0, 0), "fill", 80.0) is state
    assert play.undo(state) is state and play.clear(state) is state

    slower = fill_all(playing(". .\n. .", clues, best={2: 10}), [Cell(1, 0), Cell(0, 1)], now=1.0)
    slower = fill_all(slower, [Cell(1, 1)], now=30.0)
    assert slower.ended_at is not None and not slower.is_record and slower.best == {2: 10}


def test_any_grid_that_fits_the_clues_counts_and_crosses_dont_matter():
    diagonal = Clues(rows=[[1], [1]], columns=[[1], [1]])
    state = fill_all(playing("x .\n. x", diagonal), [Cell(1, 0), Cell(0, 1)])
    assert state.ended_at is not None


def test_seconds_count_whole_seconds_up_to_99_59():
    assert play.seconds_between(None, 5.0) == 0
    assert play.seconds_between(1.0, 2.999) == 1
    assert play.seconds_between(3.0, 1.0) == 0
    assert play.seconds_between(0.0, 10_000.0) == MAX_SECONDS
    assert [play.format_time(seconds) for seconds in (0, 65, MAX_SECONDS)] == ["0:00", "1:05", "99:59"]


def test_new_game_never_repeats_the_picture_just_played_and_keeps_the_best():
    for seed in range(30):
        state = play.start_game(game, 5, "picture", seed, {5: 40})
        following = play.new_game(game, state, 5, "picture", seed + 100)
        assert following.number != state.number
        assert following.best == {5: 40}
        assert following.grid == play.empty_grid(5)
    bigger = play.new_game(game, play.start_game(game, 5, "picture", 1, {}), 10, "picture", 2)
    assert bigger.size == 10 and len(bigger.grid) == 10 and len(bigger.clues.rows) == 10


# The app


@pytest.fixture
def app(tmp_path, monkeypatch):
    os.environ.setdefault("SDL_VIDEODRIVER", "dummy")
    import pygame

    from games.nonogram.app import App
    from games.shared import storage

    monkeypatch.setattr(storage, "PATH", tmp_path / "python.json")
    pygame.init()
    surface = pygame.Surface((1040, 760))
    app = App(game)
    app.draw(surface, pygame.Rect(24, 56, 992, 692))
    return app, surface


def center_of(app, cell):
    return (int(app.squares_left + (cell.col + 0.5) * app.unit), int(app.squares_top + (cell.row + 0.5) * app.unit))


def mouse(app, kind, cell, button=1):
    import pygame

    events = {"down": pygame.MOUSEBUTTONDOWN, "move": pygame.MOUSEMOTION, "up": pygame.MOUSEBUTTONUP}
    attributes = {"pos": center_of(app, cell)}
    if kind != "move":
        attributes["button"] = button
    else:
        attributes.update(rel=(0, 0), buttons=(0, 0, 0))
    app.handle_event(pygame.event.Event(events[kind], attributes))


def key(app, name, mod=0):
    import pygame

    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=name, mod=mod))
    app.handle_event(pygame.event.Event(pygame.KEYUP, key=name, mod=mod))


def test_the_app_fills_crosses_drags_and_undoes(app):
    import pygame

    app, surface = app
    mouse(app, "down", Cell(0, 0))
    mouse(app, "up", Cell(0, 0))
    mouse(app, "down", Cell(1, 0), button=3)
    mouse(app, "up", Cell(1, 0), button=3)
    assert draw(app.state.grid).splitlines()[0] == "# x . . ."
    mouse(app, "down", Cell(0, 2))
    mouse(app, "move", Cell(2, 2))
    mouse(app, "move", Cell(3, 2))
    assert app.describe() == "Filling 4 squares."
    mouse(app, "up", Cell(3, 2))
    assert draw(app.state.grid).splitlines()[2] == "# # # # ."
    key(app, pygame.K_z, pygame.KMOD_CTRL)
    assert draw(app.state.grid).splitlines()[2] == ". . . . ."
    app.draw(surface, pygame.Rect(24, 56, 992, 692))


def test_the_keyboard_moves_a_cursor_and_marks_squares(app):
    import pygame

    app, surface = app
    key(app, pygame.K_RIGHT)
    assert app.cursor.cell == Cell(0, 0)
    key(app, pygame.K_RIGHT)
    key(app, pygame.K_DOWN)
    key(app, pygame.K_SPACE)
    key(app, pygame.K_RIGHT)
    key(app, pygame.K_x)
    assert draw(app.state.grid).splitlines()[1] == ". # x . ."
    # A key that repeats while held down marks only once.
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_SPACE, mod=0))
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_SPACE, mod=0))
    assert app.state.grid[1][2] == "empty"
    assert app.describe().startswith("Empty square. Row 2: ")
    app.draw(surface, pygame.Rect(24, 56, 992, 692))


def test_the_app_plays_a_picture_to_the_end_and_remembers_the_best(app):
    import pygame

    from games.nonogram.app import load_best

    app, surface = app
    picture = PICTURES[5][app.state.number].grid
    for row, line in enumerate(picture):
        for col, mark in enumerate(line):
            if mark == "filled":
                mouse(app, "down", Cell(col, row))
                mouse(app, "up", Cell(col, row))
                app.update(0.5)
    assert app.is_over()
    assert app.describe() == f"Solved! It’s {app.state.name}."
    assert load_best() == app.state.best and 5 in app.state.best
    assert not app.result_visible()
    for _ in range(120):
        app.update(1 / 60)
        app.draw(surface, pygame.Rect(24, 56, 992, 692))
    assert app.result_visible()
    new_game = app.result_buttons[0]
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=new_game.rect.center, button=1))
    assert not app.is_over() and app.state.grid == play.empty_grid(5)


def test_best_times_load_only_whole_seconds(app):
    from games.nonogram.app import load_best
    from games.shared import storage

    storage.save("nonogram.best", {"5": 12, "10": "fast"})
    assert load_best() == {5: 12}
    storage.save("nonogram.best", [1, 2])
    assert load_best() == {}
