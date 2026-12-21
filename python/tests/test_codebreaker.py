import pygame
import pytest

from games.codebreaker import game, saved
from games.codebreaker import state as play
from games.codebreaker.app import App
from games.codebreaker.model import CODE_LENGTH, COLORS, MAX_GUESSES, Answer, Turn
from games.codebreaker.pegs import describe_code
from games.shared import storage

CODE = [0, 4, 5, 2]


def seeded(seed: int):
    """Random numbers that come out the same in every run."""
    state = {"value": seed}

    def random() -> float:
        state["value"] = (state["value"] * 1664525 + 1013904223) % 4294967296
        return state["value"] / 4294967296

    return random


def typed(state, *colors):
    for color in colors:
        state = play.add(game, state, color)
    return state


def guessing(state, guess):
    """Types in a guess and checks it."""
    return play.check(game, typed(state, *guess))


def test_new_code_makes_codes_of_four_pegs_in_the_six_colors():
    random = seeded(1)
    codes = [play.new_code(game, random) for _ in range(200)]
    assert all(len(code) == CODE_LENGTH for code in codes)
    assert {color for code in codes for color in code} == set(range(COLORS))


def test_adds_pegs_up_to_four_and_takes_the_last_one_back():
    start = play.start_game(CODE, None)
    full = typed(start, 1, 2, 3, 4, 5)
    assert full.guess == [1, 2, 3, 4]
    assert play.remove(game, full).guess == [1, 2, 3]
    assert play.remove(game, start).guess == []


def test_checks_only_a_full_guess():
    half = play.check(game, typed(play.start_game(CODE, None), 1))
    assert half.history == ()
    assert half.guess == [1]


def test_answers_a_guess_and_starts_the_next_one():
    after = guessing(play.start_game(CODE, None), [0, 2, 2, 1])
    assert after.history == (Turn([0, 2, 2, 1], Answer(1, 1)),)
    assert after.guess == []
    assert after.status == "playing"


def test_wins_with_the_code_and_records_the_fewest_guesses():
    won = guessing(guessing(play.start_game(CODE, None), [3, 0, 5, 2]), CODE)
    assert won.status == "won"
    assert won.best == 2
    assert won.is_record

    slower = guessing(play.start_game(CODE, 1), CODE)
    assert (slower.best, slower.is_record) == (1, False)

    faster = guessing(play.start_game(CODE, 5), CODE)
    assert (faster.best, faster.is_record) == (1, True)


def test_loses_after_ten_wrong_guesses():
    state = play.start_game(CODE, 3)
    for _ in range(MAX_GUESSES - 1):
        state = guessing(state, [1, 1, 1, 1])
    assert state.status == "playing"
    lost = guessing(state, [1, 1, 1, 1])
    assert lost.status == "lost"
    assert len(lost.history) == MAX_GUESSES
    assert lost.best == 3


def test_ignores_the_pegs_and_the_board_once_the_game_is_over():
    gave_up = play.give_up(typed(play.start_game(CODE, None), 3))
    assert gave_up.status == "gave_up"
    after = guessing(play.remove(game, typed(gave_up, 1)), CODE)
    assert after is gave_up
    assert play.give_up(gave_up) is gave_up


def test_starts_a_new_game_with_a_new_round_and_the_same_best():
    won = guessing(play.start_game(CODE, None), CODE)
    following = play.new_game(won, [1, 1, 2, 2])
    assert following == play.start_game([1, 1, 2, 2], 1, round=1)


def test_the_possible_codes_always_include_the_code_and_guessing_the_first_wins_in_time():
    codes = game.all_codes(CODE_LENGTH, COLORS)
    random = seeded(7)
    for _ in range(50):
        state = play.start_game(play.new_code(game, random), None)
        while state.status == "playing":
            possible = game.still_possible(codes, list(state.history))
            assert state.code in possible
            state = guessing(state, possible[0])
        assert state.status == "won"


def test_the_possible_codes_are_only_the_code_once_it_is_cracked():
    history = [Turn(CODE, game.answer(CODE, CODE))]
    assert game.still_possible(game.all_codes(CODE_LENGTH, COLORS), history) == [CODE]


def test_read_best_keeps_only_a_sensible_number_of_guesses():
    assert saved.read_best(4) == 4
    assert saved.read_best(None) is None
    assert saved.read_best(0) is None
    assert saved.read_best(2.5) is None
    assert saved.read_best(MAX_GUESSES + 1) is None
    assert saved.read_best("3") is None
    assert saved.read_best(True) is None


def test_describes_codes_in_words():
    assert describe_code([0, 2, 2, 5]) == "red, blue, blue, white"
    assert describe_code([7]) == "color 7"


# The game on the screen, driven by events as a player would.


@pytest.fixture
def screen(tmp_path, monkeypatch):
    monkeypatch.setenv("SDL_VIDEODRIVER", "dummy")
    monkeypatch.setattr(storage, "PATH", tmp_path / "python.json")
    pygame.display.init()
    pygame.font.init()
    yield pygame.Surface((1040, 760))
    pygame.display.quit()


def frame(app, surface, seconds=1 / 60):
    app.update(seconds)
    app.draw(surface, pygame.Rect(24, 56, 992, 692))


def click(app, pos):
    app.handle_event(pygame.event.Event(pygame.MOUSEMOTION, pos=pos, rel=(0, 0), buttons=(0, 0, 0)))
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=pos, button=1))


def press(app, key):
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=key, mod=0, unicode="", scancode=0))


def test_a_whole_game_with_mouse_and_keys(screen):
    app = App(game)
    app.state = play.start_game(CODE, None)
    frame(app, screen)
    assert app.readout_text() == "Pick 4 colors, then press Check."
    for color in [0, 2, 2]:
        click(app, app.pick_buttons[color].rect.center)
        frame(app, screen)
    press(app, pygame.K_2)
    frame(app, screen)
    assert app.state.guess == [0, 2, 2, 1]
    assert app.readout_text() == "Red, blue, blue, yellow: press Check."
    click(app, app.back_button.rect.center)
    frame(app, screen)
    assert app.readout_text() == "Red, blue, blue: 1 more to pick."
    press(app, pygame.K_KP2)
    press(app, pygame.K_RETURN)
    frame(app, screen)
    assert app.state.history == (Turn([0, 2, 2, 1], Answer(1, 1)),)
    assert app.readout_text() == "Guess 1: ● 1 right place, ○ 1 wrong place"

    click(app, app.show_button.rect.center)
    frame(app, screen)
    assert app.show_possible and saved.load_show_possible()
    assert app.possible_count() == len(game.still_possible(game.all_codes(4, 6), list(app.state.history)))

    for color in CODE:
        press(app, getattr(pygame, f"K_{color + 1}"))
    frame(app, screen)
    click(app, app.check_button.rect.center)
    frame(app, screen)
    assert app.state.status == "won"
    assert app.readout_text() == "Cracked in 2 guesses!"
    assert saved.load_best() == 2
    assert not app.result_shows()
    for _ in range(40):
        frame(app, screen)
    assert app.result_shows()
    click(app, app.result_button.rect.center)
    frame(app, screen)
    assert app.state.status == "playing"
    assert app.state.history == ()
    assert app.state.best == 2


def test_give_up_shows_the_code_and_new_game_starts_over(screen):
    app = App(game)
    frame(app, screen)
    press(app, pygame.K_3)
    click(app, app.give_up_button.rect.center)
    frame(app, screen)
    assert app.state.status == "gave_up"
    assert app.readout_text() == "That was the code. Try another one!"
    press(app, pygame.K_1)
    assert app.state.guess == [2]
    for _ in range(40):
        frame(app, screen)
    click(app, app.new_button.rect.center)
    frame(app, screen)
    assert app.state.status == "playing" and app.state.round == 1


def test_the_app_runs_on_the_starters(screen):
    import learn.codebreaker as starters

    app = App(starters)
    frame(app, screen)
    for key in [pygame.K_1, pygame.K_2, pygame.K_BACKSPACE, pygame.K_RETURN]:
        press(app, key)
        frame(app, screen)
    click(app, app.show_button.rect.center)
    frame(app, screen)
    assert app.possible_count() == 0
    click(app, app.give_up_button.rect.center)
    for _ in range(40):
        frame(app, screen)
    assert app.state.code == [0, 0, 0, 0]
