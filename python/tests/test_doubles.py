import os
import random

import pytest

from games.doubles import game, sprites
from games.doubles import state as play
from games.doubles.drawing import board_from, draw
from games.doubles.model import TARGET, Cell, Turn


def fixed_random(seed: int):
    """Always the same series of numbers from 0 up to 1."""

    def next_number() -> float:
        nonlocal seed
        seed = seed * 16807 % 2147483647
        return (seed - 1) / 2147483646

    return next_number


def tiles(board) -> int:
    return sum(1 for row in board for value in row if value)


def test_a_new_board_has_two_tiles_of_2_or_4():
    for seed in range(1, 21):
        board = play.create_board(game, fixed_random(seed))
        assert len(board) == 4 and all(len(row) == 4 for row in board)
        assert tiles(board) == 2
        assert {value for row in board for value in row} <= {0, 2, 4}


def test_a_move_slides_scores_and_adds_a_tile():
    start = play.start_game(board_from("2 2 . .\n. . . .\n. . . .\n. . . 4"), 10)
    after = play.move(game, start, "left", lambda: 0)
    assert after.present.score == 4
    assert after.best == 10
    assert after.previous is start.present
    assert after.present.direction == "left"
    # The new tile lands on the first empty square: random() is 0.
    assert after.present.added == Cell(0, 1)
    assert draw(after.present.board) == "4 2 . .\n. . . .\n. . . .\n4 . . ."


def test_the_best_score_follows_the_score():
    start = play.start_game(board_from("8 8 . .\n. . . .\n. . . .\n. . . ."), 0)
    after = play.move(game, start, "right", lambda: 0.5)
    assert after.present.score == 16
    assert after.best == 16
    assert after.best_before == 0
    assert play.is_record(after)


def test_an_arrow_that_changes_nothing_is_blocked_and_keeps_the_turn():
    start = play.start_game(board_from("2 4 . .\n. . . .\n. . . .\n. . . ."), 0)
    after = play.move(game, start, "left")
    assert after.blocked == "left"
    assert after.present is start.present
    assert after.previous is None
    moved = play.move(game, after, "right", lambda: 0)
    assert moved.blocked is None


def test_undo_takes_back_one_move():
    start = play.start_game(board_from("2 2 . .\n. . . .\n. . . .\n. . . ."), 0)
    after = play.move(game, start, "left", lambda: 0)
    back = play.undo(game, after)
    assert back.present is start.present
    assert back.previous is None
    assert back.undone
    assert play.undo(game, back) is back


def test_making_the_target_waits_until_the_player_keeps_going():
    start = play.start_game(board_from("512 512 . .\n. . . .\n. . . .\n. . . ."), 0)
    after = play.move(game, start, "left", lambda: 0)
    assert game.highest_tile(after.present.board) == TARGET
    assert play.is_waiting(game, after)
    assert play.move(game, after, "right") is after
    going = play.keep_going(after)
    assert not play.is_waiting(game, going)
    assert play.move(game, going, "right", lambda: 0).present.direction == "right"


def test_a_stuck_board_is_over_and_ignores_moves():
    stuck = play.start_game(board_from("2 4 2 4\n4 2 4 2\n2 4 2 4\n4 2 4 2"), 0)
    assert play.is_over(game, stuck)
    assert play.move(game, stuck, "left") is stuck


def test_a_new_game_keeps_the_best_and_counts_the_round():
    start = play.start_game(board_from("8 8 . .\n. . . .\n. . . .\n. . . ."), 0, round=3)
    after = play.move(game, start, "left", lambda: 0)
    fresh = play.new_game(game, after, fixed_random(5))
    assert fresh.round == 4
    assert fresh.best == 16 and fresh.best_before == 16
    assert fresh.present.score == 0 and fresh.previous is None
    assert tiles(fresh.present.board) == 2


def test_a_whole_game_ends_with_no_moves_left():
    random_number = fixed_random(42)
    current = play.start_game(play.create_board(game, random_number), 0)
    directions = ["left", "down", "right", "up"]
    moves = 0
    while not play.is_over(game, current) and moves < 5000:
        if play.is_waiting(game, current):
            current = play.keep_going(current)
        before = current
        current = play.move(game, current, directions[int(random_number() * 4)], random_number)
        if current.present is not before.present:
            assert tiles(current.present.board) <= tiles(before.present.board) + 1
            assert current.present.score >= before.present.score
        moves += 1
    assert play.is_over(game, current)
    assert current.best == current.present.score


def test_the_layout_follows_tiles_that_slide_and_merge():
    start = board_from("2 2 4 .\n. . . .\n. . . .\n. . . 8")
    layout = sprites.fresh_layout(start)
    keys = {(sprite.row, sprite.col): sprite.key for sprite in layout.sprites}
    moved = game.move(start, "left").board
    moved[3][3] = 2
    after = sprites.move_layout(layout, moved, "left", Cell(3, 3))
    kinds = sorted((sprite.kind, sprite.row, sprite.col) for sprite in after.sprites)
    assert kinds == [
        ("added", 3, 3),
        ("gone", 0, 0),
        ("gone", 0, 0),
        ("merged", 0, 0),
        ("slid", 0, 1),
        ("slid", 3, 0),
    ]
    slid = {(sprite.row, sprite.col): sprite.key for sprite in after.sprites if sprite.kind == "slid"}
    assert slid[(0, 1)] == keys[(0, 2)]
    assert slid[(3, 0)] == keys[(3, 3)]


def test_boards_that_dont_fit_a_move_are_just_redrawn():
    start = board_from("2 . . .\n. . . .\n. . . .\n. . . .")
    layout = sprites.fresh_layout(start)
    # A starter that doesn't slide yet: the 2 stays, and a 4 appears from nowhere.
    after = sprites.move_layout(layout, board_from("2 . . 4\n. . . .\n. . . .\n. . . ."), "right", None)
    assert sorted((sprite.kind, sprite.value) for sprite in after.sprites) == [("added", 4), ("still", 2)]
    assert sprites.match_layout(layout, [[2], None, "x"]).sprites[0].kind == "still"


@pytest.fixture
def app(tmp_path, monkeypatch):
    os.environ.setdefault("SDL_VIDEODRIVER", "dummy")
    import pygame

    from games.doubles.app import App
    from games.shared import storage

    monkeypatch.setattr(storage, "PATH", tmp_path / "python.json")
    random.seed(7)
    pygame.init()
    surface = pygame.Surface((1040, 760))
    app = App(game)
    app.draw(surface, pygame.Rect(24, 56, 992, 692))
    return app, surface


def frame(app, surface, seconds=1 / 60):
    import pygame

    app.update(seconds)
    app.draw(surface, pygame.Rect(24, 56, 992, 692))


def press(app, surface, key, mod=0):
    import pygame

    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=key, mod=mod))
    app.handle_event(pygame.event.Event(pygame.KEYUP, key=key, mod=mod))
    frame(app, surface)


def test_the_app_moves_with_keys_and_takes_back_with_u(app):
    import pygame

    from games.doubles.app import load_best

    app, surface = app
    app.state = play.start_game(board_from("2 2 . .\n. . . .\n. . . .\n. . . ."), 0)
    frame(app, surface)
    press(app, surface, pygame.K_a)
    assert app.state.present.board[0][0] == 4
    assert app.state.present.score == 4
    assert load_best() == 4
    assert app.describe() == "Slid left: one pair joined, +4."
    press(app, surface, pygame.K_u)
    assert app.state.present.score == 0
    assert app.describe() == "You took back the last move."
    press(app, surface, pygame.K_LEFT)
    press(app, surface, pygame.K_z, pygame.KMOD_CTRL)
    assert app.state.present.score == 0


def test_holding_a_key_makes_one_move(app):
    import pygame

    app, surface = app
    app.state = play.start_game(board_from("2 . . .\n. . . .\n. . . .\n. . . ."), 0)
    frame(app, surface)
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_RIGHT, mod=0))
    first = app.state
    assert first.present.direction == "right"
    # The key repeats while it is held down: no more moves.
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_RIGHT, mod=0))
    assert app.state is first
    app.handle_event(pygame.event.Event(pygame.KEYUP, key=pygame.K_RIGHT, mod=0))
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_DOWN, mod=0))
    assert app.state.present.direction == "down"


def test_dragging_on_the_board_slides_once_and_a_blocked_arrow_says_so(app):
    import pygame

    app, surface = app
    app.state = play.start_game(board_from("2 . . .\n. . . .\n. . . .\n. . . ."), 0)
    frame(app, surface)
    center = app.board_rect.center
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=center, button=1))
    app.handle_event(pygame.event.Event(pygame.MOUSEMOTION, pos=(center[0] + 10, center[1]), buttons=(1, 0, 0)))
    assert app.state.previous is None
    app.handle_event(pygame.event.Event(pygame.MOUSEMOTION, pos=(center[0] + 5, center[1] + 40), buttons=(1, 0, 0)))
    assert app.state.present.direction == "down"
    moved = app.state
    app.handle_event(pygame.event.Event(pygame.MOUSEMOTION, pos=(center[0] + 5, center[1] + 120), buttons=(1, 0, 0)))
    assert app.state is moved
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONUP, pos=center, button=1))
    app.state = play.start_game(board_from("2 . . .\n. . . .\n. . . .\n. . . ."), 0)
    frame(app, surface)
    press(app, surface, pygame.K_UP)
    assert app.describe() == "Nothing can slide up."
    assert app.nudge is not None


def test_the_buttons_under_the_board_work(app):
    import pygame

    app, surface = app
    app.state = play.start_game(board_from("2 2 . .\n. . . .\n. . . .\n. . . ."), 0)
    frame(app, surface)
    right = app.arrow_buttons[3]
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=right.rect.center, button=1))
    assert app.state.present.board[0][3] == 4
    frame(app, surface)
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=app.undo_button.rect.center, button=1))
    assert app.state.present.score == 0
    frame(app, surface)
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=app.new_button.rect.center, button=1))
    assert app.state.round == 1


def test_the_target_waits_for_keep_going(app):
    import pygame

    app, surface = app
    app.state = play.start_game(board_from("512 512 . .\n. . . .\n. . . .\n. . . ."), 0)
    frame(app, surface)
    press(app, surface, pygame.K_LEFT)
    assert app.is_waiting()
    assert app.result_buttons() == []
    for _ in range(40):
        frame(app, surface)
    assert [button.label for button in app.result_buttons()] == ["New game", "Keep going"]
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=app.keep_going_button.rect.center, button=1))
    assert not app.is_waiting()
    assert app.state.keep_going


def test_a_whole_game_through_the_window(app):
    import pygame

    from games.doubles.app import load_best

    app, surface = app
    keys = [pygame.K_LEFT, pygame.K_DOWN, pygame.K_RIGHT, pygame.K_UP, pygame.K_w, pygame.K_a, pygame.K_s, pygame.K_d]
    presses = 0
    while not app.is_over() and presses < 5000:
        if app.is_waiting():
            press(app, surface, pygame.K_RETURN)
        press(app, surface, keys[presses % len(keys)])
        presses += 1
    assert app.is_over()
    assert app.describe() == "No moves left."
    assert load_best() == app.state.best == app.state.present.score
    for _ in range(40):
        frame(app, surface)
    labels = [button.label for button in app.result_buttons()]
    assert labels == ["Undo", "New game"]
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=app.over_new_button.rect.center, button=1))
    frame(app, surface)
    assert not app.is_over()
    assert app.state.present.score == 0
    assert app.state.best == load_best()


def test_the_game_runs_on_the_starters():
    import pygame

    import learn.doubles as starters
    from games.doubles.app import App

    os.environ.setdefault("SDL_VIDEODRIVER", "dummy")
    pygame.init()
    surface = pygame.Surface((1040, 760))
    app = App(starters)
    for key in [pygame.K_LEFT, pygame.K_RIGHT, pygame.K_u, pygame.K_RETURN]:
        press(app, surface, key)
    assert tiles(app.state.present.board) == 0
