from dataclasses import replace

import pygame
import pytest

from games.echo import game
from games.echo import sound as echo_sound
from games.echo import state as play
from games.echo.model import FLASH_SECONDS, ROUND_PAUSE, START_PAUSE
from games.shared import storage


def showing(sequence, **changes):
    """A game showing sequence, at the start of its playback."""
    return replace(play.start_game(0), **{"sequence": tuple(sequence), "status": "showing", "clock": 0.0, **changes})


def repeating(sequence, **changes):
    """A game waiting for the player to repeat sequence."""
    return showing(sequence, **{"status": "repeating", **changes})


def wait(state, seconds):
    """Advances in small steps, as the screen would, for seconds."""
    left = seconds
    while left > 1e-9:
        state = play.advance(game, state, min(0.01, left))
        left -= 0.01
    return state


def watch(state):
    """The pads that light up during the playback, in order."""
    seen = []
    last_key = None
    while state.status == "showing":
        lit = play.light(game, state)
        if lit and lit.key != last_key:
            seen.append(lit.pad)
        last_key = lit.key if lit else None
        state = play.advance(game, state, 0.01)
    return seen


def test_a_new_game_starts_with_one_random_pad_after_a_short_pause():
    state = play.new_game(game, replace(play.start_game(6), game=2), lambda: 0.6)
    assert state.sequence == (2,)
    assert state.status == "showing"
    assert state.clock == -START_PAUSE
    assert state.best == 6
    assert state.game == 3
    assert play.light(game, state) is None


def test_the_playback_lights_every_pad_in_turn_the_same_one_twice_too():
    assert watch(showing([2, 0, 0, 3])) == [2, 0, 0, 3]


def test_the_playback_ends_with_the_players_turn():
    state = showing([1, 2])
    almost = play.advance(game, state, play.playback_seconds(game, state) - 0.01)
    assert almost.status == "showing"
    done = play.advance(game, almost, 0.02)
    assert done.status == "repeating"
    assert done.presses == ()


def test_the_playback_gets_faster_each_round():
    assert play.playback_seconds(game, showing([0, 1, 2])) == pytest.approx(3 / 2.5)
    assert play.playback_seconds(game, showing([0] * 20)) == pytest.approx(20 / 4)


def test_time_is_kept_only_when_something_moves():
    assert play.is_moving(showing([0]))
    waiting = repeating([0])
    assert not play.is_moving(waiting)
    assert play.advance(game, waiting, 1) is waiting
    assert not play.is_moving(replace(waiting, status="over"))


def test_a_press_before_the_game_starts_only_plays_the_pad():
    state = play.press(game, play.start_game(0), 3)
    assert state.status == "ready"
    assert state.presses == ()
    assert play.light(game, state).pad == 3
    assert play.is_moving(state)
    later = wait(state, FLASH_SECONDS + 0.05)
    assert play.light(game, later) is None
    assert not play.is_moving(later)


def test_a_press_does_nothing_during_the_playback():
    state = showing([0, 1])
    assert play.press(game, state, 0) is state


def test_right_presses_count():
    state = play.press(game, repeating([2, 1, 3]), 2)
    assert state.status == "repeating"
    assert state.presses == (2,)
    assert play.light(game, state).pad == 2


def test_two_quick_presses_of_one_pad_light_it_anew():
    first = play.press(game, repeating([1, 1, 3]), 1)
    second = play.press(game, play.advance(game, first, 0.05), 1)
    assert play.light(game, second).pad == 1
    assert play.light(game, second).key != play.light(game, first).key


def test_the_last_pad_starts_the_next_round_one_pad_longer():
    state = repeating([2, 1], score=1)
    state = play.press(game, play.press(game, state, 2), 1, lambda: 0.99)
    assert state.status == "showing"
    assert state.score == 2
    assert state.sequence == (2, 1, 3)
    assert state.clock == -ROUND_PAUSE
    assert watch(state) == [1, 2, 1, 3]


def test_a_wrong_pad_ends_the_game_and_the_best_score_is_kept():
    def lose(score):
        return play.press(game, repeating([2, 1, 0, 3], score=score, best=5, presses=(2,)), 3)

    low = lose(3)
    assert low.status == "over"
    assert low.presses == (2, 3)
    assert (low.best, low.is_record) == (5, False)
    assert play.light(game, low) is None
    assert play.expected_pad(low) == 1
    assert (lose(7).best, lose(7).is_record) == (7, True)


def test_pause_and_play_the_sequence_again_when_going_on():
    state = repeating([0, 1, 2], presses=(0, 1))
    paused = play.toggle_pause(state)
    assert paused.status == "paused"
    assert not play.is_moving(paused)
    resumed = play.toggle_pause(paused)
    assert resumed.status == "showing"
    assert resumed.presses == ()
    assert resumed.clock == -START_PAUSE


def test_leaving_the_window_pauses_only_the_playback():
    assert play.pause(showing([0])).status == "paused"
    state = repeating([0])
    assert play.pause(state) is state


def test_a_new_game_keeps_the_best_score():
    over = repeating([0, 1], status="over", score=4, best=9)
    following = play.new_game(game, over, lambda: 0.3)
    assert following.status == "showing"
    assert following.sequence == (1,)
    assert following.score == 0
    assert following.best == 9


def test_a_whole_game_plays_through():
    state = play.new_game(game, play.start_game(2), lambda: 0)
    for round_ in range(1, 6):
        state = wait(state, 10)
        assert state.status == "repeating"
        for pad in state.sequence:
            state = play.press(game, state, pad, lambda: 0.5)
        assert state.score == round_
    state = wait(state, 10)
    state = play.press(game, state, 3, lambda: 0)
    assert state.status == "over"
    assert state.best == 5
    assert state.is_record


def test_a_speed_of_zero_plays_at_one_pad_a_second_instead_of_forever():
    class Stuck:
        def __getattr__(self, name):
            return getattr(game, name)

        @staticmethod
        def speed_for(round):
            return 0

    assert play.playback_seconds(Stuck(), showing([0, 1])) == 2


def test_a_press_past_the_end_is_wrong_while_rounds_never_end():
    class EndlessRounds:
        def __getattr__(self, name):
            return getattr(game, name)

        @staticmethod
        def is_round_complete(sequence, presses):
            return False

    rules = EndlessRounds()
    state = play.press(rules, repeating([2]), 2)
    assert state.status == "repeating"
    state = play.press(rules, state, 2)
    assert state.status == "over"
    assert play.expected_pad(state) is None


def test_the_tones_are_16_bit_samples_that_start_and_end_quietly():
    samples = echo_sound.tone_samples(392.0, 8000, 2)
    assert samples.typecode == "h"
    assert len(samples) == round(8000 * echo_sound.TONE_SECONDS) * 2
    assert samples[0] == samples[1] == 0
    assert max(samples) == pytest.approx(echo_sound.TONE_VOLUME * 32767, rel=0.02)
    assert abs(samples[-1]) < 200
    buzz = echo_sound.buzz_samples(8000, 1)
    assert len(buzz) == round(8000 * echo_sound.BUZZ_SECONDS)


@pytest.fixture
def window(tmp_path, monkeypatch):
    monkeypatch.setattr(storage, "PATH", tmp_path / "scores.json")
    # The buttons ask where the mouse is, which needs the video system, but no window.
    monkeypatch.setenv("SDL_VIDEODRIVER", "dummy")
    monkeypatch.setenv("SDL_AUDIODRIVER", "dummy")
    pygame.display.init()
    pygame.font.init()
    yield pygame.Surface((1040, 760))
    pygame.mixer.quit()


def test_the_window_plays_with_the_keyboard_and_the_mouse(window):
    from games.echo.app import App

    app = App(game)
    rect = pygame.Rect(24, 56, 992, 692)
    app.draw(window, rect)

    def run(seconds):
        for _ in range(round(seconds * 60)):
            app.update(1 / 60)
            app.draw(window, rect)

    def key(k, up=True):
        app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=k, mod=0))
        if up:
            app.handle_event(pygame.event.Event(pygame.KEYUP, key=k, mod=0))

    def click(pos):
        app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=pos, button=1))
        app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONUP, pos=pos, button=1))

    # Before Start, a key only plays its pad; a key held down plays it once.
    key(pygame.K_3, up=False)
    assert play.light(game, app.state).pad == 2
    count = app.state.press_count
    key(pygame.K_3)
    assert app.state.press_count == count
    # Enter starts; the mouse and the arrow keys press the pads.
    key(pygame.K_RETURN)
    assert app.state.status == "showing"
    for round_ in (1, 2, 3):
        run(5)
        assert app.state.status == "repeating"
        for pad in app.state.sequence:
            if round_ == 2:
                key([pygame.K_UP, pygame.K_RIGHT, pygame.K_LEFT, pygame.K_DOWN][pad])
            else:
                click(app.pad_rects[pad].center)
        assert app.state.score == round_
    # Leaving the window pauses the playback; the Resume button goes on.
    app.handle_event(pygame.event.Event(pygame.WINDOWFOCUSLOST))
    assert app.state.status == "paused"
    app.draw(window, rect)
    click(app.resume_button.rect.center)
    assert app.state.status == "showing"
    run(6)
    wrong = (app.state.sequence[0] + 1) % 4
    key(pygame.K_1 + wrong)
    assert app.state.status == "over"
    run(1)
    assert app.state.best == 3
    assert storage.load("echo.best", 0) == 3
    # M mutes, and the result panel's button starts again.
    key(pygame.K_m)
    assert storage.load("echo.sound", True) is False
    click(app.result_button.rect.center)
    assert app.state.status == "showing"
    assert app.state.score == 0


def test_the_game_runs_silently_without_a_sound_device(window, monkeypatch):
    from games.echo.app import App

    def no_sound(*args, **kwargs):
        raise pygame.error("No available audio device")

    pygame.mixer.quit()
    monkeypatch.setattr(pygame.mixer, "init", no_sound)
    app = App(game)
    assert not app.sound.works
    rect = pygame.Rect(24, 56, 992, 692)
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_SPACE, mod=0))
    for _ in range(120):
        app.update(1 / 60)
        app.draw(window, rect)
    assert app.state.status == "repeating"
    app.press((app.state.sequence[0] + 1) % 4)
    app.update(1 / 60)
    assert app.state.status == "over"
