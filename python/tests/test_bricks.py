import math
from dataclasses import replace

import pygame
import pytest

from games.bricks import game
from games.bricks import state as play
from games.bricks.model import BALL_RADIUS, HEIGHT, LIVES, PADDLE_SPEED, PADDLE_WIDTH, PADDLE_Y, WIDTH, Ball, Brick, Rect
from games.shared import storage


def brick(x, y, row=0):
    return Brick(float(x), float(y), 44.0, 18.0, row)


def playing(**changes):
    """A game with the ball in flight, nothing else in the way unless asked."""
    return replace(play.start_game(game, 0), **{"bricks": [brick(2, 40)], "status": "playing", **changes})


def run(state, seconds):
    """Runs the game for seconds, a frame of a sixtieth at a time."""
    for _ in range(round(seconds * 60)):
        state = play.advance(game, state, 1 / 60)
    return state


def flying(x, y, vx, vy):
    return Ball(float(x), float(y), float(vx), float(vy))


def test_start_game_waits_with_the_ball_on_the_paddle_in_front_of_a_whole_wall():
    state = play.start_game(game, 12)
    assert state.status == "serve"
    assert state.best == 12
    assert state.lives == LIVES
    assert state.level == 1
    assert state.bricks == game.build_wall()
    assert state.ball == play.resting_ball(WIDTH / 2)
    assert state.ball.y + BALL_RADIUS == PADDLE_Y


def test_launch_sends_the_ball_up_toward_the_middle_at_the_speed_of_the_level():
    for paddle, side in [(100, 1), (400, -1)]:
        launched = play.launch(game, play.aim(game, play.start_game(game, 0), paddle))
        assert launched.status == "playing"
        assert math.copysign(1, launched.ball.vx) == side
        assert launched.ball.vy < 0
        assert math.hypot(launched.ball.vx, launched.ball.vy) == pytest.approx(game.speed_for(1))


def test_launch_does_nothing_unless_a_ball_waits():
    state = playing()
    assert play.launch(game, state) is state


def test_aim_moves_the_paddle_and_a_waiting_ball_with_it():
    state = play.aim(game, play.start_game(game, 0), 100)
    assert state.paddle == 100
    assert state.ball == play.resting_ball(100)


def test_aim_keeps_the_paddle_on_the_field():
    assert play.aim(game, play.start_game(game, 0), -50).paddle == PADDLE_WIDTH / 2
    assert play.aim(game, play.start_game(game, 0), WIDTH + 50).paddle == WIDTH - PADDLE_WIDTH / 2


def test_aim_ignores_the_pointer_while_paused_or_over():
    for status in ["paused", "over"]:
        state = playing(status=status)
        assert play.aim(game, state, 100) is state


def test_the_keys_move_the_paddle_as_time_passes():
    state = play.steer(play.start_game(game, 0), 1)
    moved = play.advance(game, state, 0.05)
    assert moved.paddle == pytest.approx(WIDTH / 2 + PADDLE_SPEED * 0.05)
    assert moved.ball.x == moved.paddle
    assert moved.status == "serve"


def test_advance_does_nothing_while_paused_or_over_or_while_a_ball_waits_untouched():
    for state in [playing(status="paused"), playing(status="over"), play.start_game(game, 0)]:
        assert play.advance(game, state, 0.05) is state


def test_advance_moves_the_ball_and_bounces_it_off_the_walls():
    state = run(playing(ball=flying(20, 200, -300, 0)), 0.1)
    assert state.ball.vx == 300
    assert state.ball.x > BALL_RADIUS


def test_advance_bounces_the_ball_off_the_paddle_at_an_angle():
    state = run(playing(paddle=240.0, ball=flying(258, 280, 0, 300)), 0.25)
    assert state.ball.vy < 0
    assert state.ball.vx > 0
    assert state.lives == LIVES


def test_advance_breaks_a_brick_scores_and_bounces_back():
    state = run(playing(bricks=[brick(100, 40, 0), brick(300, 40, 4)], ball=flying(122, 100, 0, -300)), 0.25)
    assert state.bricks == [brick(300, 40, 4)]
    assert state.score == 50
    assert state.hits == 1
    assert state.broken == [brick(100, 40, 0)]
    assert state.ball.vy == 300


def test_a_fast_ball_does_not_go_through_a_brick_in_a_long_frame():
    state = play.advance(game, playing(bricks=[brick(100, 100), brick(300, 40)], ball=flying(122, 140, 0, -450)), 0.1)
    assert len(state.bricks) == 1
    assert state.ball.vy == 450
    assert state.ball.y > 100 + 18


def test_a_missed_ball_takes_a_life_and_the_next_waits_on_the_paddle():
    state = play.advance(game, playing(paddle=60.0, ball=flying(400, HEIGHT, 0, 300)), 0.1)
    assert state.lives == LIVES - 1
    assert state.status == "serve"
    assert state.serve == "missed"
    assert state.ball == play.resting_ball(60)


def test_the_last_ball_ends_the_game_and_the_best_score_is_kept():
    def miss(score):
        return play.advance(game, playing(lives=1, score=score, best=100, ball=flying(400, HEIGHT, 0, 300)), 0.1)

    assert (miss(40).status, miss(40).lives, miss(40).best, miss(40).is_record) == ("over", 0, 100, False)
    assert (miss(140).status, miss(140).best, miss(140).is_record) == ("over", 140, True)


def test_the_last_brick_starts_the_next_level_faster():
    state = run(playing(paddle=300.0, bricks=[brick(100, 40)], ball=flying(122, 100, 0, -300)), 0.25)
    assert state.level == 2
    assert state.status == "serve"
    assert state.serve == "cleared"
    assert state.bricks == game.build_wall()
    assert state.ball == play.resting_ball(300)
    ball = play.launch(game, state).ball
    assert math.hypot(ball.vx, ball.vy) == pytest.approx(game.speed_for(2))
    assert game.speed_for(2) > game.speed_for(1)


def test_a_perfect_paddle_clears_a_whole_wall():
    state = play.launch(game, play.start_game(game, 0))
    frame = 0
    while frame < 60 * 600 and state.level == 1:
        # Keep the paddle under the ball, a little to one side to vary the angle.
        state = play.aim(game, state, state.ball.x + (12 if (frame >> 7) % 2 else -12))
        state = play.advance(game, state, 1 / 60)
        if state.status == "serve":
            state = play.launch(game, state)
        frame += 1
    assert state.level == 2
    assert state.lives == LIVES
    assert state.score == 10 * (10 + 20 + 30 + 40 + 50)


def test_one_key_launches_pauses_and_goes_on():
    state = play.toggle_pause(game, play.start_game(game, 0))
    assert state.status == "playing"
    state = play.toggle_pause(game, state)
    assert state.status == "paused"
    assert play.toggle_pause(game, state).status == "playing"
    over = playing(status="over")
    assert play.toggle_pause(game, over) is over


def test_leaving_pauses_and_lets_go_of_the_keys():
    state = play.pause(playing(steer=-1))
    assert (state.status, state.steer) == ("paused", 0)


def test_a_new_game_keeps_the_best_score():
    over = playing(status="over", score=90, best=300, level=3)
    assert play.new_game(game, over) == play.start_game(game, 300)


def test_paddle_rect_is_the_paddle_around_its_middle():
    assert play.paddle_rect(100) == Rect(100 - PADDLE_WIDTH / 2, PADDLE_Y, PADDLE_WIDTH, 10)


def test_a_learner_index_out_of_the_list_breaks_nothing():
    class Wrong:
        def __getattr__(self, name):
            return getattr(game, name)

        @staticmethod
        def hit_brick(ball, bricks):
            return -1

    state = playing(ball=flying(24, 63, 0, -300), bricks=[brick(2, 40), brick(300, 40)])
    assert play.advance(Wrong(), state, 0.05).bricks == state.bricks


@pytest.fixture
def window(tmp_path, monkeypatch):
    from games.bricks.app import App

    monkeypatch.setattr(storage, "PATH", tmp_path / "scores.json")
    # The buttons ask where the mouse is, which needs the video system, but no window.
    monkeypatch.setenv("SDL_VIDEODRIVER", "dummy")
    pygame.display.init()
    pygame.font.init()
    surface = pygame.Surface((1040, 760))
    app = App(game)

    def frame(seconds=1 / 60):
        app.update(seconds)
        app.draw(surface, pygame.Rect(24, 56, 992, 692))

    frame()
    return app, frame


def key(app, kind, code):
    app.handle_event(pygame.event.Event(kind, key=code, mod=0))


def test_the_window_plays_with_the_mouse(window):
    app, frame = window
    board = app.board_rect
    # Pointing moves the paddle, and the ball waits on it.
    app.handle_event(pygame.event.Event(pygame.MOUSEMOTION, pos=(board.x + board.width // 4, board.centery), rel=(0, 0), buttons=(0, 0, 0)))
    assert app.state.paddle == pytest.approx(WIDTH / 4, abs=1)
    assert app.state.ball.x == app.state.paddle
    # A click on the board launches the ball, toward the middle.
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=board.center, button=1))
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONUP, pos=board.center, button=1))
    assert app.state.status == "playing"
    assert app.state.ball.vx > 0
    for _ in range(10):
        frame()
    assert app.state.ball.y < play.resting_ball(0).y
    # Leaving the window pauses; a click on Resume goes on.
    app.handle_event(pygame.event.Event(pygame.WINDOWFOCUSLOST))
    assert app.state.status == "paused"
    frame()
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=app.resume_button.rect.center, button=1))
    assert app.state.status == "playing"


def test_the_window_plays_with_the_keys_to_the_end(window):
    app, frame = window
    # A and the left arrow push the paddle while held.
    key(app, pygame.KEYDOWN, pygame.K_a)
    frame(0.1)
    assert app.state.paddle == pytest.approx(WIDTH / 2 - PADDLE_SPEED * 0.1)
    key(app, pygame.KEYUP, pygame.K_a)
    frame(0.1)
    assert app.state.paddle == pytest.approx(WIDTH / 2 - PADDLE_SPEED * 0.1)
    key(app, pygame.KEYDOWN, pygame.K_d)
    frame(0.1)
    assert app.state.paddle == pytest.approx(WIDTH / 2)
    # Both ways at once: the paddle stays.
    key(app, pygame.KEYDOWN, pygame.K_LEFT)
    frame(0.1)
    assert app.state.paddle == pytest.approx(WIDTH / 2)
    key(app, pygame.KEYUP, pygame.K_LEFT)
    key(app, pygame.KEYUP, pygame.K_d)
    # Space launches, and P pauses and goes on, once for each press.
    key(app, pygame.KEYDOWN, pygame.K_SPACE)
    assert app.state.status == "playing"
    key(app, pygame.KEYUP, pygame.K_SPACE)
    key(app, pygame.KEYDOWN, pygame.K_p)
    key(app, pygame.KEYDOWN, pygame.K_p)
    assert app.state.status == "paused"
    key(app, pygame.KEYUP, pygame.K_p)
    key(app, pygame.KEYDOWN, pygame.K_p)
    assert app.state.status == "playing"
    # Without the paddle in the way, three balls get away.
    for _ in range(3):
        app.state = replace(app.state, paddle=WIDTH - PADDLE_WIDTH / 2)
        for _ in range(200):
            frame()
            if app.state.status == "serve":
                key(app, pygame.KEYDOWN, pygame.K_UP)
                break
    for _ in range(40):
        frame()
    assert app.state.status == "over"
    assert app.showing_result()
    key(app, pygame.KEYDOWN, pygame.K_RETURN)
    assert app.state.status == "serve"
    assert app.state.lives == LIVES
