from dataclasses import replace

import pygame
import pytest

from games.shared import storage
from games.snake import game
from games.snake import state as play
from games.snake.model import COLS, ROWS, START_SNAKE, Cell

#: Enough seconds for one move at any speed.
LONG = 1


def playing(**changes):
    return replace(play.start_game(game, 0, lambda: 0), **{"status": "playing", **changes})


def moves(state, count):
    """Advances move by move, count times."""
    for _ in range(count):
        state = play.advance(game, state, LONG, lambda: 0)
    return state


def is_on_snake(state, cell):
    return any(game.same_cell(part, cell) for part in state.snake)


def test_start_game_waits_for_the_first_key_with_the_food_off_the_snake():
    for random in [0, 0.25, 0.5, 0.999]:
        state = play.start_game(game, 7, lambda: random)
        assert state.status == "ready"
        assert state.best == 7
        assert state.snake == list(START_SNAKE)
        assert not is_on_snake(state, state.food)


def test_advance_moves_only_once_enough_time_has_passed():
    start = playing(food=Cell(0, 0))
    waiting = play.advance(game, start, 0.1)
    assert waiting.snake is start.snake
    moved = play.advance(game, waiting, 0.1)
    assert moved.snake[0] == Cell(6, 7)
    assert moved.wait == pytest.approx(0)


def test_advance_moves_at_most_one_cell_at_a_time_however_long_the_wait():
    moved = play.advance(game, playing(food=Cell(0, 0)), 10)
    assert moved.snake[0] == Cell(6, 7)


def test_advance_does_nothing_unless_the_game_is_being_played():
    for status in ["ready", "paused", "over"]:
        state = playing(status=status)
        assert play.advance(game, state, LONG) is state


def test_eating_grows_scores_and_puts_new_food_off_the_snake():
    state = play.advance(game, playing(food=Cell(6, 7)), LONG, lambda: 0)
    assert len(state.snake) == 4
    assert state.score == 1
    assert state.food == Cell(0, 0)
    assert not is_on_snake(state, state.food)


def test_the_game_ends_at_the_wall_with_the_snake_where_it_was():
    before = moves(playing(food=Cell(0, 0)), COLS - 6)
    assert before.snake[0] == Cell(COLS - 1, 7)
    after = play.advance(game, before, LONG)
    assert after.status == "over"
    assert after.ending == "wall"
    assert after.snake is before.snake


def test_the_game_ends_when_the_snake_runs_into_itself():
    state = playing(
        snake=[Cell(5, 5), Cell(4, 5), Cell(4, 6), Cell(5, 6), Cell(6, 6), Cell(7, 6)],
        direction="right",
        turns=("down",),
        food=Cell(0, 0),
    )
    over = play.advance(game, state, LONG)
    assert over.status == "over"
    assert over.ending == "self"


def test_the_best_score_is_kept_and_a_new_one_marked():
    def crash(score):
        # A snake about to leave the board at the top
        return play.advance(game, playing(score=score, best=5, snake=[Cell(0, 0)], direction="up"), LONG)

    assert (crash(3).best, crash(3).is_record) == (5, False)
    assert (crash(8).best, crash(8).is_record) == (8, True)


def test_filling_the_board_wins():
    path = [Cell(COLS - 1 - i if row % 2 else i, row) for row in range(ROWS) for i in range(COLS)]
    snake = path[:-1][::-1]
    state = play.advance(game, playing(snake=snake, food=path[-1], direction="right"), LONG)
    assert len(state.snake) == COLS * ROWS
    assert state.food is None
    assert state.status == "over"
    assert state.ending == "full"


def test_steer_starts_a_waiting_game_and_resumes_a_paused_one():
    assert play.steer(game, play.start_game(game, 0), "up").status == "playing"
    assert play.steer(game, playing(status="paused"), "up").status == "playing"
    over = playing(status="over")
    assert play.steer(game, over, "up") is over


def test_quick_turns_line_up_and_make_one_per_move():
    state = playing(food=Cell(0, 0))
    state = play.steer(game, play.steer(game, state, "up"), "left")
    assert state.turns == ("up", "left")
    state = moves(state, 2)
    assert state.snake[0] == Cell(4, 6)
    assert state.direction == "left"
    assert state.turns == ()


def test_a_u_turn_is_ignored_also_against_a_turn_that_still_waits():
    state = playing()
    assert play.steer(game, state, "left") is state
    assert play.steer(game, play.steer(game, state, "up"), "down").turns == ("up",)


def test_only_a_few_turns_are_remembered():
    state = playing()
    for direction in ["up", "left", "down", "right", "up"]:
        state = play.steer(game, state, direction)
    assert state.turns == ("up", "left", "down")


def test_pause_and_go_on():
    paused = play.toggle_pause(playing())
    assert paused.status == "paused"
    assert play.toggle_pause(paused).status == "playing"
    assert play.pause(paused) is paused
    assert play.toggle_pause(play.start_game(game, 0)).status == "playing"


def test_a_new_game_keeps_the_best_score():
    over = playing(status="over", score=4, best=9, round=2)
    following = play.new_game(game, over, lambda: 0)
    assert following.status == "ready"
    assert following.score == 0
    assert following.best == 9
    assert following.round == 3


def test_a_speed_of_zero_stops_the_snake_instead_of_crashing():
    class Stuck:
        def __getattr__(self, name):
            return getattr(game, name)

        @staticmethod
        def speed_for(length):
            return 0

    state = playing(food=Cell(0, 0))
    assert play.advance(Stuck(), state, LONG).snake is state.snake


def test_the_window_plays_with_the_keyboard_and_the_mouse(tmp_path, monkeypatch):
    from games.snake.app import App

    monkeypatch.setattr(storage, "PATH", tmp_path / "scores.json")
    # The buttons ask where the mouse is, which needs the video system, but no window.
    monkeypatch.setenv("SDL_VIDEODRIVER", "dummy")
    pygame.display.init()
    pygame.font.init()
    surface = pygame.Surface((1040, 760))
    app = App(game)
    app.draw(surface, pygame.Rect(24, 56, 992, 692))
    x, y = app.board_rect.center

    def click(pos, to=None):
        app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=pos, button=1))
        if to:
            app.handle_event(pygame.event.Event(pygame.MOUSEMOTION, pos=to, rel=(0, 0), buttons=(1, 0, 0)))
        app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONUP, pos=to or pos, button=1))

    def press(key):
        app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=key, mod=0))

    # A click on the board starts the game, and a drag steers.
    click((x, y))
    assert app.state.status == "playing"
    click((x, y), (x, y - 40))
    assert app.state.turns == ("up",)
    # Leaving the window pauses; P goes on.
    app.handle_event(pygame.event.Event(pygame.WINDOWFOCUSLOST))
    assert app.state.status == "paused"
    press(pygame.K_p)
    assert app.state.status == "playing"
    # W A S D steer too.
    press(pygame.K_a)
    assert app.state.turns == ("up", "left")
    for _ in range(100):
        app.update(0.1)
        app.draw(surface, pygame.Rect(24, 56, 992, 692))
    assert app.state.status == "over"
    assert app.state.ending == "wall"
    press(pygame.K_RETURN)
    assert app.state.status == "ready"
    assert app.state.round == 1
