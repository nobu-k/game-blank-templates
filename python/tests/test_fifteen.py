import os
from collections import deque

import pytest

from games.fifteen import game
from games.fifteen import state as play
from games.fifteen.puzzles import draw, is_complete, is_solvable, puzzle_from

NO_BEST = {3: None, 4: None}


def fixed_random(seed: int):
    """Always the same series of numbers from 0 up to 1."""

    def next_number() -> float:
        nonlocal seed
        seed = seed * 16807 % 2147483647
        return (seed - 1) / 2147483646

    return next_number


def solve_small(start: list[int]) -> list[int]:
    """The fewest single slides that solve a 3 × 3 puzzle, as indexes to click."""
    goal = tuple(play.solved_tiles(3))
    came_from = {tuple(start): None}
    frontier = deque([start])
    while frontier and goal not in came_from:
        tiles = frontier.popleft()
        for index in range(9):
            if not game.can_slide(tiles, index, 3):
                continue
            after = game.slide(tiles, index)
            if tuple(after) in came_from:
                continue
            came_from[tuple(after)] = (tuple(tiles), index)
            frontier.append(after)
    path = []
    step = came_from[goal]
    while step:
        before, index = step
        path.insert(0, index)
        step = came_from[before]
    return path


@pytest.mark.parametrize("size", [3, 4])
def test_create_tiles_shuffles_a_puzzle_that_can_be_solved(size):
    for seed in range(1, 21):
        tiles = play.create_tiles(game, size, fixed_random(seed))
        assert len(tiles) == size * size
        assert is_complete(tiles)
        assert is_solvable(tiles, size)
        assert not game.is_solved(tiles)


def test_count_moves_counts_every_tile_that_slid_but_not_the_gap():
    start = puzzle_from("1 2 3 4 . 5 6 7 8")
    assert play.count_moves(start, start) == 0
    assert play.count_moves(start, puzzle_from("1 2 3 4 5 . 6 7 8")) == 1
    assert play.count_moves(start, puzzle_from("1 . 3 4 2 5 6 7 8")) == 1
    line = puzzle_from(". 1 2 3 4 5 6 7 8")
    assert play.count_moves(line, puzzle_from("1 2 . 3 4 5 6 7 8")) == 2


ONE_LEFT = puzzle_from("1 2 3 4 5 6 7 . 8")


def test_slides_whole_lines_counts_each_tile_and_starts_the_clock():
    start = play.start_game(game, 3, puzzle_from(". 1 2 3 4 5 6 7 8"), NO_BEST)
    after = play.slide(game, start, 2, 5.0)
    assert draw(after.tiles, 3) == "1 2 .\n3 4 5\n6 7 8"
    assert after.moves == 2
    assert after.started_at == 5.0
    assert after.previous is start.tiles

    later = play.slide(game, after, 5, 9.0)
    assert later.moves == 3
    assert later.started_at == 5.0


def test_ignores_clicks_on_tiles_that_cant_move_and_on_the_gap():
    start = play.start_game(game, 3, puzzle_from("1 2 3 4 . 5 6 7 8"), NO_BEST)
    assert play.slide(game, start, 0, 1.0) is start
    assert play.slide(game, start, 4, 1.0) is start


def test_stops_the_clock_and_records_the_fewest_moves_when_solved():
    start = play.start_game(game, 3, ONE_LEFT, NO_BEST)
    won = play.slide(game, start, 8, 7.0)
    assert won.solved_at == 7.0
    assert won.is_record
    assert won.best == {3: 1, 4: None}
    assert play.slide(game, won, 7, 8.0) is won


def test_keeps_a_better_best():
    start = play.start_game(game, 3, puzzle_from("1 2 3 4 5 6 . 7 8"), {3: 1, 4: 50})
    won = play.slide(game, start, 8, 1.0)
    assert won.solved_at == 1.0
    assert not won.is_record
    assert won.best == {3: 1, 4: 50}


def test_a_clock_that_starts_at_zero_still_counts():
    start = play.start_game(game, 3, puzzle_from("1 2 3 4 5 6 . 7 8"), NO_BEST)
    first = play.slide(game, start, 7, 0.0)
    assert first.started_at == 0.0
    assert play.slide(game, first, 8, 3.0).started_at == 0.0


def test_doesnt_count_a_puzzle_that_started_out_solved():
    start = play.start_game(game, 3, play.solved_tiles(3), NO_BEST)
    assert start.started_solved
    out = play.slide(game, start, 7, 1.0)
    back = play.slide(game, out, 8, 2.0)
    assert back.solved_at == 2.0
    assert not back.is_record
    assert back.best == NO_BEST


def test_restarts_from_the_same_tiles_and_starts_new_games_keeping_the_best():
    start = play.start_game(game, 3, ONE_LEFT, {3: 9, 4: None})
    moved = play.slide(game, start, 6, 1.0)
    assert play.restart(game, moved) == start

    fresh = play.new_game(game, moved, 4, play.solved_tiles(4))
    assert fresh.size == 4
    assert fresh.moves == 0
    assert fresh.best == {3: 9, 4: None}


def test_plays_a_shuffled_8_puzzle_through_to_the_end():
    current = play.start_game(game, 3, play.create_tiles(game, 3, fixed_random(42)), NO_BEST)
    path = solve_small(current.tiles)
    for move, index in enumerate(path):
        assert current.solved_at is None
        assert game.find_gap(current.tiles) != index
        current = play.slide(game, current, index, float(move + 1))
    assert current.moves == len(path)
    assert current.solved_at == float(len(path))
    assert current.best[3] == len(path)


@pytest.fixture
def app(tmp_path, monkeypatch):
    os.environ.setdefault("SDL_VIDEODRIVER", "dummy")
    import pygame

    from games.fifteen.app import App
    from games.shared import storage

    monkeypatch.setattr(storage, "PATH", tmp_path / "python.json")
    pygame.init()
    surface = pygame.Surface((1040, 760))
    app = App(game)
    app.draw(surface, pygame.Rect(24, 56, 992, 692))
    return app, surface


def center_of(app, index):
    size = app.state.size
    rect = app.board_rect
    row, col = divmod(index, size)
    return (int(rect.x + (col + 0.5) * rect.width / size), int(rect.y + (row + 0.5) * rect.height / size))


def test_the_app_plays_with_mouse_and_keys_and_remembers_the_best(app):
    import pygame

    from games.fifteen.app import load_best

    app, surface = app
    app.state = play.start_game(game, 3, puzzle_from("1 2 3 4 . 6 7 5 8"), NO_BEST)
    app.draw(surface, pygame.Rect(24, 56, 992, 692))
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_UP, mod=0))
    assert draw(app.state.tiles, 3) == "1 2 3\n4 5 6\n7 . 8"
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=center_of(app, 6), button=1))
    assert app.state.moves == 2
    app.update(1 / 60)
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=center_of(app, 8), button=1))
    assert app.state.moves == 4
    assert app.state.tiles == play.solved_tiles(3)
    assert app.is_over()
    assert load_best() == {3: 4, 4: None}
    for _ in range(40):
        app.update(1 / 60)
        app.draw(surface, pygame.Rect(24, 56, 992, 692))
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=app.result_button.rect.center, button=1))
    assert not app.is_over()
    assert app.state.moves == 0 and app.state.best == {3: 4, 4: None}
