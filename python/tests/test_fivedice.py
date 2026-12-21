import random

import pygame
import pytest

from games.fivedice import game
from games.fivedice import state as play
from games.fivedice.app import App
from games.fivedice.describe import describe_sheet
from games.fivedice.model import CATEGORIES, LOWER, UPPER
from games.shared import storage


def fixed_random(seed: int):
    """Always the same series of numbers from 0 up to 1."""
    return random.Random(seed).random


def rolled(dice, state=None):
    """A state in the middle of a turn, with these dice already rolled once."""
    from dataclasses import replace

    return replace(state or play.start_game(0), dice=list(dice), rolls=1)


def test_a_new_game_has_an_empty_sheet_and_the_dice_in_the_cup():
    state = play.start_game(120)
    assert state.sheet == {} and state.rolls == 0
    assert state.kept == [False] * 5
    assert state.best == state.best_before == 120
    assert play.turn_number(state.sheet) == 1
    assert play.can_roll(state) and not play.can_keep(state)


def test_rolling_throws_every_die_the_same_way_for_the_same_numbers():
    first = play.roll(game, play.start_game(0), fixed_random(1))
    assert first.rolls == 1 and len(first.dice) == 5
    assert all(die in range(1, 7) for die in first.dice)
    assert first.rolled_at == (1, 1, 1, 1, 1)
    assert play.roll(game, play.start_game(0), fixed_random(1)).dice == first.dice


def test_kept_dice_stay_and_only_the_others_count_as_rolled():
    state = play.roll(game, play.start_game(0), fixed_random(2))
    state = play.keep(play.keep(state, 0), 3)
    assert state.kept == [True, False, False, True, False]
    after = play.roll(game, state, fixed_random(3))
    assert after.dice[0] == state.dice[0] and after.dice[3] == state.dice[3]
    assert after.rolled_at == (1, 2, 2, 1, 2)


def test_three_rolls_a_turn_and_keeping_only_between_them():
    state = play.start_game(0)
    assert play.keep(state, 1) is state
    for seed in range(3):
        state = play.roll(game, state, fixed_random(seed))
    assert state.rolls == 3 and not play.can_roll(state)
    assert play.roll(game, state, fixed_random(9)) is state
    assert play.keep(state, 1) is state


def test_a_kept_die_can_go_again_and_missing_dice_are_ignored():
    state = play.roll(game, play.start_game(0), fixed_random(4))
    state = play.keep(play.keep(state, 2), 2)
    assert state.kept == [False] * 5
    assert play.keep(state, 7) is state and play.keep(state, -1) is state


def test_scoring_needs_a_roll_then_writes_the_score_and_starts_the_next_turn():
    fresh = play.start_game(0)
    assert play.score(game, fresh, "chance") is fresh
    from dataclasses import replace

    state = play.score(game, replace(rolled([2, 5, 2, 5, 5]), kept=[True, False, True, False, False]), "full_house")
    assert state.sheet == {"full_house": 25}
    assert state.rolls == 0 and state.kept == [False] * 5
    assert state.last == "full_house"
    assert play.turn_number(state.sheet) == 2


def test_a_row_the_dice_dont_make_scores_0_and_no_row_scores_twice():
    state = play.score(game, rolled([1, 2, 3, 4, 6]), "five_kind")
    assert state.sheet["five_kind"] == 0
    again = rolled([6, 6, 6, 6, 6], state)
    assert play.score(game, again, "five_kind") is again


def test_the_game_ends_when_the_sheet_is_full_and_keeps_the_best_total():
    from dataclasses import replace

    sheet = {category: 10 for category in CATEGORIES if category != "five_kind"}
    almost = rolled([6, 6, 6, 6, 6], replace(play.start_game(100), sheet=sheet))
    assert not play.is_over(almost)
    over = play.score(game, almost, "five_kind")
    assert play.is_over(over)
    assert game.total_score(over.sheet) == 120 + 50
    assert over.best == 170 and over.best_before == 100
    assert not play.can_roll(over)
    assert play.roll(game, over, fixed_random(1)) is over
    after = play.new_game(over)
    assert after.sheet == {} and after.best == after.best_before == 170
    assert after.roll_count == over.roll_count


def test_a_higher_best_score_stays():
    from dataclasses import replace

    sheet = {category: 0 for category in CATEGORIES if category != "chance"}
    over = play.score(game, rolled([1, 1, 1, 1, 2], replace(play.start_game(500), sheet=sheet)), "chance")
    assert play.is_over(over) and over.best == 500


def test_whole_games_write_exactly_what_score_for_gives():
    rng = random.Random(42)
    for _ in range(20):
        state = play.start_game(0)
        for turn in range(1, 14):
            assert play.turn_number(state.sheet) == turn
            state = play.roll(game, state, rng.random)
            # Keep the sixes, and roll the rest twice more.
            for index, die in enumerate(state.dice):
                if die == 6:
                    state = play.keep(state, index)
            state = play.roll(game, play.roll(game, state, rng.random), rng.random)
            category = rng.choice([each for each in CATEGORIES if each not in state.sheet])
            expected = game.score_for(category, state.dice)
            state = play.score(game, state, category)
            assert state.sheet[category] == expected
        assert play.is_over(state)
        bonus = 35 if play.upper_sum(state.sheet) >= 63 else 0
        assert game.total_score(state.sheet) == sum(state.sheet.values()) + bonus


def test_made_of_names_every_combination_in_sheet_order():
    assert play.made_of(game, [3, 3, 3, 3, 3]) == ["Three of a kind", "Four of a kind", "Five of a kind"]
    assert play.made_of(game, [2, 5, 2, 5, 5]) == ["Three of a kind", "Full house"]
    assert play.made_of(game, [6, 2, 5, 3, 4]) == ["Small straight", "Large straight"]
    assert play.made_of(game, [1, 1, 3, 4, 6]) == []


def test_upper_sum_and_describe():
    assert play.upper_sum({}) == 0
    assert play.upper_sum({"twos": 6, "sixes": 24, "chance": 30}) == 30
    assert describe_sheet({}) == "nothing scored yet: {}"
    assert describe_sheet({"chance": 22, "ones": 3}) == "'ones': 3\n'chance': 22"
    assert CATEGORIES == UPPER + LOWER and len(CATEGORIES) == 13


def test_read_best():
    assert play.read_best(240) == 240
    assert play.read_best(240.5) == 240
    assert play.read_best(-3) == 0
    assert play.read_best("240") == 0
    assert play.read_best(None) == 0
    assert play.read_best(float("nan")) == 0


# The game on the screen, driven with events.


@pytest.fixture
def screen(monkeypatch, tmp_path):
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
    app.handle_event(pygame.event.Event(pygame.KEYUP, key=key, mod=0, unicode="", scancode=0))


def test_a_whole_game_with_mouse_and_keys(screen):
    app = App(game, fixed_random(7))
    frame(app, screen)
    assert app.describe() == "Turn 1 of 13: roll the dice."
    for turn in range(13):
        if turn % 2:
            click(app, app.roll_rect.center)
        else:
            press(app, pygame.K_SPACE)
        frame(app, screen)
        assert app.state.rolls == 1
        assert app.describe().startswith("Roll 1 of 3: ")
        # Keep the first die with the mouse and the second with a key, then roll again.
        click(app, app.die_rects[0].center)
        press(app, pygame.K_2)
        frame(app, screen)
        assert app.state.kept[:2] == [True, True]
        first = app.state.dice[:2]
        press(app, pygame.K_r)
        frame(app, screen)
        assert app.state.dice[:2] == first and app.state.rolls == 2
        open_rows = [category for category in CATEGORIES if category not in app.state.sheet]
        if turn % 2:
            click(app, app.row_rects[open_rows[-1]].center)
            assert open_rows[-1] in app.state.sheet
        else:
            press(app, pygame.K_DOWN)
            assert app.focus == open_rows[0]
            press(app, pygame.K_RETURN)
            assert open_rows[0] in app.state.sheet
        for _ in range(3):
            frame(app, screen)
    assert play.is_over(app.state)
    total = game.total_score(app.state.sheet)
    assert app.state.best == total and storage.load("fivedice.best", None) == total
    assert app.describe() == f"Game over with {total} points. A new best!"
    assert not app.result_shown()
    for _ in range(40):
        frame(app, screen)
    assert app.result_shown()
    click(app, app.result_button.rect.center)
    frame(app, screen)
    assert app.state.sheet == {} and app.state.best == total


def test_the_arrows_go_through_the_open_rows(screen):
    from dataclasses import replace

    app = App(game)
    app.state = rolled([2, 2, 3, 4, 5], replace(play.start_game(0), sheet={"twos": 4, "three_kind": 0}))
    frame(app, screen)
    press(app, pygame.K_UP)
    assert app.focus == "ones"
    press(app, pygame.K_DOWN)
    assert app.focus == "threes"
    press(app, pygame.K_RIGHT)
    assert app.focus == "full_house"
    press(app, pygame.K_RIGHT)
    assert app.focus == "full_house"
    press(app, pygame.K_UP)
    assert app.focus == "four_kind"
    press(app, pygame.K_UP)
    assert app.focus == "sixes"
    press(app, pygame.K_LEFT)
    assert app.focus == "sixes"
    press(app, pygame.K_RIGHT)
    assert app.focus == "five_kind"
    press(app, pygame.K_RETURN)
    assert app.state.sheet["five_kind"] == 0 and app.focus is None
    frame(app, screen)


def test_the_new_game_button_starts_over(screen):
    app = App(game, fixed_random(3))
    press(app, pygame.K_SPACE)
    frame(app, screen)
    press(app, pygame.K_DOWN)
    press(app, pygame.K_RETURN)
    frame(app, screen)
    assert len(app.state.sheet) == 1
    click(app, app.new_button.rect.center)
    frame(app, screen)
    assert app.state.sheet == {} and app.state.rolls == 0


def test_the_app_runs_on_the_starters(screen):
    import learn.fivedice as starters

    app = App(starters, fixed_random(5))
    frame(app, screen)
    for _ in range(13):
        press(app, pygame.K_SPACE)
        frame(app, screen, 0.3)
        assert app.state.dice == [1, 1, 1, 1, 1]
        press(app, pygame.K_1)
        press(app, pygame.K_DOWN)
        press(app, pygame.K_RETURN)
        frame(app, screen, 0.3)
    assert play.is_over(app.state)
    assert app.state.best == 0
    for _ in range(4):
        frame(app, screen, 0.3)
    assert app.result_shown()


def test_odd_dice_from_an_unfinished_step_dont_crash_the_app(screen):
    import types

    rules = types.SimpleNamespace(**{name: getattr(game, name) for name in dir(game) if not name.startswith("_")})
    # Four dice, one of them a 0: a roll that forgot to add 1, and lost a die.
    rules.roll_dice = lambda dice, kept, random=None: [0, 5, 2, 3]
    app = App(rules)
    press(app, pygame.K_SPACE)
    for _ in range(40):
        frame(app, screen)
    press(app, pygame.K_4)
    press(app, pygame.K_5)
    frame(app, screen)
    assert app.describe().startswith("Roll 1 of 3: 0 5 2 3")
    assert app.state.kept == [False, False, False, True, False]
