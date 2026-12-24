"""Learning mode's guide, the message over the game, the lesson window and
its code box draw without errors and react to the mouse and keyboard."""

from __future__ import annotations

import importlib
import sys
import types

import pygame
import pytest

from games.samegame import game
from games.shared import storage
from games.shared.checks import measure
from games.shared.codebox import CodeBox
from games.shared.feedback import Broke, Closer, Further, Passed, Same
from games.shared.guide import Guide
from games.shared.lesson_window import DONE_KEY, LESSON_BY_ID, LessonWindow, mixed_up
from games.shared.lessons import LESSONS

STEPS = importlib.import_module("learn.samegame.steps").STEPS


@pytest.fixture(autouse=True)
def screen(tmp_path, monkeypatch):
    monkeypatch.setattr(storage, "PATH", tmp_path / "python.json")
    pygame.init()
    return pygame.Surface((1440, 820))


def rules(solved: int):
    """The finished SameGame functions, but with the steps from solved on
    giving nothing, so that the first solved steps pass."""
    functions = {step.name: getattr(game, step.name) for step in STEPS}
    for step in STEPS[solved:]:
        functions[step.name] = lambda *args, **kwargs: None
    return types.SimpleNamespace(**functions)


def progress(solved: int):
    return measure(STEPS, rules(solved))


def click(pos, button=1):
    return pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=pos, button=button)


def key(code, mod=0):
    return pygame.event.Event(pygame.KEYDOWN, key=code, mod=mod, unicode="")


GUIDE = pygame.Rect(1020, 0, 420, 820)
AREA = pygame.Rect(0, 44, 1020, 776)
NEWS = [None, Passed(0, 1), Passed(1, 4), Passed(12, 13), Broke(2, 1), Closer(1, 3), Further(3, 1), Same(1, True), Same(1, False)]


@pytest.mark.parametrize("news", NEWS, ids=[repr(each) for each in NEWS])
@pytest.mark.parametrize("age", [0.0, 0.7, 3.0])
def test_the_guide_and_its_message_draw_for_every_kind_of_news(screen, news, age):
    guide = Guide(LessonWindow())
    solved = news.now if isinstance(news, (Passed, Broke)) else 1
    guide.tell(news)
    guide.update(age)
    guide.draw(screen, GUIDE, "samegame", progress(solved), None, "09:54:28")
    guide.draw_toast(screen, AREA, progress(solved))
    assert guide.content_height > 0
    assert bool(guide.toast_rect.width) == (news is not None)


def test_the_guide_draws_code_that_cannot_run(screen):
    guide = Guide()
    guide.draw(screen, GUIDE, "samegame", None, "step01_random_color.py, line 3\nSyntaxError: invalid syntax")
    assert guide.content_height > 0


def test_the_message_goes_away_after_a_while_or_when_closed(screen):
    guide = Guide()
    guide.tell(Closer(1, 2))
    guide.draw_toast(screen, AREA, progress(1))
    assert guide.toast_showing()
    assert guide.handle_event(click(guide.toast_close_rect.center))
    assert not guide.toast_showing()

    guide.tell(Passed(0, 1))
    guide.update(7.9)
    assert guide.toast_showing()
    guide.update(0.2)
    assert not guide.toast_showing()
    guide.tell(Same(0, False))
    guide.update(5.1)
    assert not guide.toast_showing()


def test_a_click_on_the_message_scrolls_the_guide_to_the_top(screen):
    guide = Guide()
    guide.tell(Broke(2, 1))
    guide.draw(screen, pygame.Rect(1020, 0, 420, 300), "samegame", progress(1), None)
    guide.scroll = 200
    guide.draw_toast(screen, AREA, progress(1))
    guide.handle_event(click(guide.toast_rect.midleft))
    assert guide.scroll == 0


def test_the_guide_offers_lessons_that_open_in_the_window(screen):
    window = LessonWindow()
    guide = Guide(window)
    guide.draw(screen, GUIDE, "samegame", progress(2), None)
    assert [lesson_id for _, lesson_id in guide.chips] == ["comprehension", "in"]
    chip, lesson_id = guide.chips[1]
    guide.handle_event(click(chip.move(GUIDE.x, GUIDE.y).center))
    assert window.view == "in"
    window.close()
    # The link to all lessons is at the bottom.
    guide.scroll = guide.content_height
    guide.draw(screen, GUIDE, "samegame", progress(2), None)
    guide.handle_event(click(guide.all_lessons[0].move(GUIDE.x, GUIDE.y - guide.scroll).center))
    assert window.view == "all"


def test_the_hint_opens_with_a_click(screen):
    guide = Guide()
    guide.draw(screen, GUIDE, "samegame", progress(0), None)
    guide.handle_event(click(guide.hint_rect.move(GUIDE.x, GUIDE.y).center))
    assert guide.hint_open


@pytest.mark.parametrize("lesson", LESSONS, ids=[lesson.id for lesson in LESSONS])
def test_every_lesson_draws_with_its_playground_and_quiz(screen, lesson):
    window = LessonWindow()
    window.open_lesson(lesson.id)
    window.running.wait()
    window.draw(screen)
    window.draw(screen)
    assert window.content_height > window.rect.height
    assert window.running.outcome.error is None


def test_the_list_of_lessons_opens_them(screen):
    window = LessonWindow()
    window.open_all()
    window.draw(screen)
    window.draw(screen)
    # The first card is the first lesson.
    cards = [rect for rect, _ in window.targets if rect.width > 200]
    window.handle_event(click(cards[0].center))
    assert window.view == LESSONS[0].id


def test_a_lesson_is_done_once_every_question_has_its_right_answer(screen):
    window = LessonWindow()
    lesson = LESSON_BY_ID["slices"]
    window.open_lesson(lesson.id)
    for number in range(len(lesson.questions)):
        window.choose(number, 1)
        assert lesson.id not in window.done
        window.choose(number, 0)
        window.draw(screen)
    assert lesson.id in window.done
    assert storage.load(DONE_KEY, []) == ["slices"]
    assert LessonWindow().done == {"slices"}


def test_a_wrong_answer_can_be_tried_in_the_playground(screen):
    window = LessonWindow()
    window.open_lesson("index")
    window.choose(0, 2)
    window.draw(screen)
    question = LESSON_BY_ID["index"].questions[0]
    window.try_code(question.code)
    assert window.code.text == question.code
    assert window.running.wait().value == question.choices[0]


def test_the_window_closes_with_escape_the_backdrop_or_its_button(screen):
    window = LessonWindow()
    window.open_lesson("loops")
    window.draw(screen)
    assert window.handle_event(key(pygame.K_ESCAPE))
    assert not window.is_open
    assert not window.handle_event(key(pygame.K_ESCAPE))

    window.open_all()
    window.draw(screen)
    window.handle_event(click((5, 5)))
    assert not window.is_open

    window.open_all()
    window.draw(screen)
    close = next(rect for rect, action in window.targets if action == window.close)
    window.handle_event(click(close.center))
    assert not window.is_open


def test_the_window_scrolls_with_the_wheel_and_keeps_every_key_from_the_game(screen):
    window = LessonWindow()
    window.open_lesson("loops")
    window.draw(screen)
    assert window.handle_event(pygame.event.Event(pygame.MOUSEWHEEL, x=0, y=-3, flipped=False, precise_x=0.0, precise_y=-3.0))
    assert window.scroll == 120
    assert window.handle_event(key(pygame.K_LEFT))
    assert window.handle_event(pygame.event.Event(pygame.TEXTINPUT, text="x"))
    assert "x" not in window.code.text.split("\n")[-1]


def test_the_choices_are_mixed_up_the_same_way_every_time():
    order = mixed_up(3, "a,b,c")
    assert sorted(order) == [0, 1, 2]
    assert order == mixed_up(3, "a,b,c")
    firsts = {mixed_up(3, ",".join(question.choices))[0] for lesson in LESSONS for question in lesson.questions}
    assert firsts == {0, 1, 2}


def test_the_code_box_edits_like_a_text_editor():
    ran = []
    box = CodeBox("for n in items:", on_run=lambda: ran.append(box.text))
    box.focused = True
    box.handle_event(key(pygame.K_RETURN))
    assert box.lines == ["for n in items:", "    "]
    box.handle_event(pygame.event.Event(pygame.TEXTINPUT, text="print(n)"))
    box.handle_event(key(pygame.K_RETURN))
    assert box.lines[-1] == "    "
    box.handle_event(key(pygame.K_BACKSPACE))
    assert box.lines[-1] == ""
    box.handle_event(key(pygame.K_BACKSPACE))
    assert box.text == "for n in items:\n    print(n)"
    box.handle_event(key(pygame.K_HOME))
    box.handle_event(key(pygame.K_DELETE))
    assert box.lines[-1] == "   print(n)"
    box.handle_event(key(pygame.K_TAB))
    box.handle_event(key(pygame.K_UP))
    box.handle_event(key(pygame.K_END))
    box.handle_event(key(pygame.K_LEFT))
    assert (box.row, box.col) == (0, len("for n in items"))
    box.handle_event(key(pygame.K_RIGHT))
    box.handle_event(key(pygame.K_RIGHT))
    assert (box.row, box.col) == (1, 0)
    box.handle_event(key(pygame.K_BACKSPACE))
    assert box.lines == ["for n in items:       print(n)"]
    box.handle_event(key(pygame.K_RETURN, pygame.KMOD_LCTRL))
    assert ran == ["for n in items:       print(n)"]


def test_the_code_box_takes_a_click_to_place_the_cursor_and_lets_go_of_others(screen):
    box = CodeBox("abc\ndef")
    box.rect = pygame.Rect(10, 10, 300, box.height())
    box.draw(screen)
    line = box.line_height()
    assert box.handle_event(click((box.rect.x + 16 + 200, box.rect.y + 12 + line + 2)))
    assert box.focused and (box.row, box.col) == (1, 3)
    assert not box.handle_event(click((400, 400)))
    assert not box.focused
    assert not box.handle_event(pygame.event.Event(pygame.TEXTINPUT, text="x"))


@pytest.fixture
def runner(monkeypatch, screen):
    from games.shared import runner as runner_module

    monkeypatch.setattr(sys, "dont_write_bytecode", sys.dont_write_bytecode)
    shown = [progress(1)]
    monkeypatch.setattr(runner_module, "learner_progress", lambda game_id, rules: shown[-1])
    made = runner_module.Runner(learn=True, game_id="samegame", size=(1440, 820))
    made.shown = shown
    return made


def test_the_runner_tells_the_guide_what_a_save_changed(runner):
    assert runner.guide.news is None
    assert runner.snapshot.finished == 1
    runner.shown.append(progress(3))
    runner.reload(fresh=True)
    assert runner.guide.news == Passed(1, 3)
    runner.reload(fresh=True)
    assert isinstance(runner.guide.news, Same) and not runner.guide.news.changed
    runner.shown.append(progress(2))
    runner.reload(fresh=True)
    assert runner.guide.news == Broke(3, 2)
    runner.step([], 0.5)
    assert runner.guide.toast_showing()
    assert runner.checked_at


def test_the_runner_starts_afresh_when_a_game_opens(runner):
    runner.shown.append(progress(3))
    runner.reload(fresh=True)
    runner.show_home()
    runner.open("samegame")
    assert runner.guide.news is None


def test_the_home_screen_opens_the_quizzes(runner):
    runner.show_home()
    runner.step([], 0.02)
    runner.step([click(runner.quizzes.rect.center)], 0.02)
    assert runner.lessons.view == "all"
    runner.step([key(pygame.K_ESCAPE)], 0.02)
    assert not runner.lessons.is_open
