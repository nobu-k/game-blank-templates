import re

import pygame
import pytest

from games.shared import storage
from games.wordguess import game, saved
from games.wordguess import state as play
from games.wordguess.app import App, balloon_count, key_name
from games.wordguess.model import CHANCES, Entry, News, Streak
from games.wordguess.words import WORDS

BANANA = Entry("BANANA", "Food")
NO_STREAK = Streak(0, 0)


def clicking(state, letters):
    """Guesses the letters one by one, as clicks on their keys would."""
    for letter in letters:
        state = play.guess(game, state, letter)
    return state


def test_the_words_are_a_few_hundred_each_once_in_capitals_with_a_clue():
    assert len(WORDS) > 300
    words = [entry.word for entry in WORDS]
    assert len(set(words)) == len(words)
    for entry in WORDS:
        assert re.fullmatch(r"[A-Z]{3,10}", entry.word)
        assert entry.category
    assert len({entry.category for entry in WORDS}) > 8


def test_the_words_start_with_banana_which_learners_get_until_they_write_pick_word():
    assert WORDS[0] == BANANA


def test_every_word_is_picked_now_and_then():
    assert play.new_entry(game, lambda: 0) is WORDS[0]
    assert play.new_entry(game, lambda: 0.999999) is WORDS[-1]


def test_shows_right_and_wrong_letters_and_ignores_a_letter_tried_before():
    start = play.start_game(BANANA, NO_STREAK)
    right = clicking(start, "A")
    assert right.guessed == ["A"]
    assert right.news == News("right", "A")

    wrong = clicking(right, "E")
    assert wrong.guessed == ["A", "E"]
    assert wrong.news == News("wrong", "E")

    again = clicking(wrong, "E")
    assert again.guessed == ["A", "E"]
    assert again.news == News("again", "E")


def test_takes_letters_from_the_keyboard_and_nothing_else():
    start = play.start_game(BANANA, NO_STREAK)
    typed = start
    for key in ["n", "left shift", "B", "return", "5"]:
        typed = play.press_key(game, typed, key)
    assert typed.guessed == ["N", "B"]
    assert play.press_key(game, start, "tab") is start


def test_wins_once_every_letter_is_found_and_counts_the_streak():
    won = clicking(play.start_game(BANANA, Streak(2, 2)), "XBNA")
    assert won.status == "won"
    assert won.streak == Streak(3, 3)
    assert won.is_record

    not_best = clicking(play.start_game(BANANA, Streak(0, 4)), "BAN")
    assert not_best.streak == Streak(1, 4)
    assert not not_best.is_record


def test_loses_after_seven_wrong_letters_and_ends_the_streak():
    start = play.start_game(BANANA, Streak(3, 5))
    almost = clicking(start, "AQWERTY")
    assert almost.status == "playing"
    lost = clicking(almost, "U")
    assert lost.status == "lost"
    assert lost.streak == Streak(0, 5)
    assert not lost.is_record
    assert CHANCES == 7


def test_ignores_letters_once_the_game_is_over():
    won = clicking(play.start_game(BANANA, NO_STREAK), "BAN")
    assert play.press_key(game, clicking(won, "Z"), "q") is won


def test_starts_a_new_game_with_a_new_word_and_round_and_keeps_the_streak():
    won = clicking(play.start_game(BANANA, NO_STREAK), "BAN")
    following = play.new_game(game, won, lambda: 0.5)
    assert following == play.start_game(play.new_entry(game, lambda: 0.5), Streak(1, 1), round=1)


def test_ends_the_streak_when_a_new_word_is_asked_for_halfway():
    start = play.start_game(BANANA, Streak(2, 6))
    fresh = play.new_game(game, start, lambda: 0)
    assert fresh.streak == Streak(2, 6)
    assert fresh.news == News("start")

    halfway = play.new_game(game, clicking(start, "A"), lambda: 0)
    assert halfway.streak == Streak(0, 6)
    assert halfway.news == News("skipped")


def test_read_streak_keeps_only_sensible_counts():
    assert saved.read_streak({"current": 2, "best": 5}) == Streak(2, 5)
    assert saved.read_streak({"current": 7, "best": 5}) == Streak(7, 7)
    assert saved.read_streak(None) == NO_STREAK
    assert saved.read_streak(3) == NO_STREAK
    assert saved.read_streak({"current": -1, "best": 2.5}) == NO_STREAK
    assert saved.read_streak({"current": "2", "best": 4}) == Streak(0, 4)
    assert saved.read_streak({"current": True, "best": 4}) == Streak(0, 4)


def test_balloon_count_is_a_number_of_balloons_the_screen_can_draw():
    assert balloon_count(4) == 4
    assert balloon_count(-2) == 0
    assert balloon_count(9) == CHANCES
    assert balloon_count(None) == CHANCES
    assert balloon_count(float("nan")) == CHANCES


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


def press(app, key, unicode=""):
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=key, mod=0, unicode=unicode, scancode=0))
    app.handle_event(pygame.event.Event(pygame.KEYUP, key=key, mod=0, unicode=unicode, scancode=0))


def type_letters(app, surface, letters):
    for letter in letters:
        press(app, pygame.key.key_code(letter.lower()), letter)
        frame(app, surface)


def key_button(app, letter):
    return app.key_buttons[ord(letter) - ord("A")]


def test_key_names_are_typed_characters_or_pygame_names():
    pygame.init()
    event = pygame.event.Event(pygame.KEYDOWN, key=pygame.K_a, mod=pygame.KMOD_SHIFT, unicode="A")
    assert key_name(event) == "A"
    assert key_name(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_RETURN, mod=0, unicode="\r")) == "return"
    assert key_name(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_LSHIFT, mod=0, unicode="")) == "left shift"
    assert key_name(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_SPACE, mod=0, unicode=" ")) == " "


def test_a_whole_game_with_mouse_and_keys(screen):
    app = App(game)
    app.state = play.start_game(BANANA, NO_STREAK)
    frame(app, screen)
    assert app.readout_text() == "Guess the word, one letter at a time."
    click(app, key_button(app, "A").rect.center)
    frame(app, screen)
    assert app.state.guessed == ["A"]
    assert app.readout_text() == "Yes, A is in the word!"
    assert not key_button(app, "A").enabled
    type_letters(app, screen, "z")
    assert app.readout_text() == "No Z in this word."
    assert app.left() == CHANCES - 1
    assert app.misses() == ["Z"]
    # A key held down guesses once, and a letter tried before costs nothing.
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_q, mod=0, unicode="q", scancode=0))
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=pygame.K_q, mod=0, unicode="q", scancode=0))
    app.handle_event(pygame.event.Event(pygame.KEYUP, key=pygame.K_q, mod=0, unicode="q", scancode=0))
    type_letters(app, screen, "Z")
    assert app.state.guessed == ["A", "Z", "Q"]
    assert app.readout_text() == "You tried Z already."
    assert [letter for letter, _ in app.tiles()] == ["", "A", "", "A", "", "A"]

    type_letters(app, screen, "bn")
    assert app.state.status == "won"
    assert app.readout_text() == "You found BANANA with 5 balloons left!"
    assert saved.load_streak() == Streak(1, 1)
    assert not app.result_shows()
    for _ in range(40):
        frame(app, screen)
    assert app.result_shows()
    press(app, pygame.K_RETURN, "\r")
    frame(app, screen)
    assert app.state.status == "playing"
    assert app.state.round == 1
    assert app.state.streak == Streak(1, 1)


def test_losing_shows_the_word_and_next_word_starts_over(screen):
    app = App(game)
    app.state = play.start_game(Entry("CHIN", "Your body"), Streak(2, 3))
    frame(app, screen)
    type_letters(app, screen, "cabdefgj")
    assert app.state.status == "lost"
    assert app.readout_text() == "Out of balloons. The word was CHIN."
    assert [tile for tile in app.tiles()] == [("C", "found"), ("H", "revealed"), ("I", "revealed"), ("N", "revealed")]
    assert saved.load_streak() == Streak(0, 3)
    for _ in range(40):
        frame(app, screen)
    click(app, app.result_button.rect.center)
    frame(app, screen)
    assert app.state.status == "playing" and app.state.round == 1


def test_new_word_halfway_ends_the_streak(screen):
    app = App(game)
    app.state = play.start_game(BANANA, Streak(2, 6))
    frame(app, screen)
    type_letters(app, screen, "a")
    click(app, app.new_button.rect.center)
    frame(app, screen)
    assert app.state.streak == Streak(0, 6)
    assert app.readout_text() == "A new word, and your streak starts again."


def test_the_app_runs_on_the_starters(screen):
    import learn.wordguess as starters

    app = App(starters)
    frame(app, screen)
    assert app.state.entry == BANANA
    click(app, key_button(app, "Q").rect.center)
    click(app, key_button(app, "Q").rect.center)
    frame(app, screen)
    type_letters(app, screen, "abc")
    assert app.state.guessed == ["Q", "Q"]
    assert app.state.status == "playing"
    assert app.left() == CHANCES
    for _ in range(40):
        frame(app, screen)
    click(app, app.new_button.rect.center)
    frame(app, screen)
    assert app.state.entry == BANANA and app.state.round == 1
