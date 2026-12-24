"""The lessons in games/shared/lessons.py: every piece of code in them runs
the way the playground runs it, so the right answers are right, and every
lesson is offered by some step (games/shared/uses.py)."""

from __future__ import annotations

import ast
import functools
import importlib
import pkgutil
from concurrent.futures import ThreadPoolExecutor

import pytest

import learn
from games.shared.lessons import LESSONS, CodeQuestion, Lesson, PickQuestion
from games.shared.playground import CRASH, Outcome, run
from games.shared.uses import features, lessons_for, lessons_for_step

GAMES = sorted(info.name for info in pkgutil.iter_modules(learn.__path__) if info.ispkg)
ALL_STEPS = [(game, step) for game in GAMES for step in importlib.import_module(f"learn.{game}.steps").STEPS]


def pieces_of_code() -> list[str]:
    codes = []
    for lesson in LESSONS:
        codes.append(lesson.example)
        for question in lesson.questions:
            codes.extend([question.code] if isinstance(question, CodeQuestion) else question.choices)
    return codes


@functools.cache
def outcomes() -> dict[str, Outcome]:
    """What every piece of code gives, run in the playground's way, a few at a time."""
    codes = list(dict.fromkeys(pieces_of_code()))
    with ThreadPoolExecutor(8) as pool:
        return dict(zip(codes, pool.map(run, codes)))


def answer(code: str) -> str:
    outcome = outcomes()[code]
    if outcome.error is not None:
        return CRASH
    assert outcome.value is not None, f"the last line has no value:\n{code}"
    return outcome.value


def all_questions():
    for lesson in LESSONS:
        for number, question in enumerate(lesson.questions):
            yield pytest.param(question, id=f"{lesson.id}.{number + 1}")


@pytest.mark.parametrize("question", list(all_questions()))
def test_the_right_answer_is_what_the_code_gives_and_no_other_one_is(question):
    assert len(set(question.choices)) == len(question.choices)
    if isinstance(question, CodeQuestion):
        last = ast.parse(question.code).body[-1]
        assert isinstance(last, ast.Expr), "the last line should be the value to guess"
        assert answer(question.code) == question.choices[0]
    else:
        right, *wrong = question.choices
        assert answer(right) == question.target
        for each in wrong:
            assert answer(each) != question.target, each


@pytest.mark.parametrize("lesson", LESSONS, ids=[lesson.id for lesson in LESSONS])
def test_the_example_runs(lesson):
    assert outcomes()[lesson.example].error is None


@pytest.mark.parametrize("lesson", LESSONS, ids=[lesson.id for lesson in LESSONS])
def test_lessons_point_only_at_lessons_that_exist(lesson):
    ids = [each.id for each in LESSONS]
    assert set(lesson.before) <= set(ids)
    assert lesson.id not in lesson.before


def test_lessons_have_different_ids():
    ids = [lesson.id for lesson in LESSONS]
    assert len(set(ids)) == len(ids)


@pytest.mark.parametrize("lesson", LESSONS, ids=[lesson.id for lesson in LESSONS])
def test_code_in_the_text_is_marked_in_pairs_of_backticks(lesson):
    texts = [*lesson.explain, *(question.why for question in lesson.questions)]
    for text in texts:
        assert text.count("`") % 2 == 0, text


@pytest.mark.parametrize("lesson", LESSONS, ids=[lesson.id for lesson in LESSONS])
def test_every_lesson_is_offered_by_at_least_one_step(lesson):
    offered = [f"{game}.{step.name}" for game, step in ALL_STEPS if lesson in lessons_for_step(game, step.name, step.hint)]
    assert offered


def offered(game: str, name: str) -> list[str]:
    step = next(step for each, step in ALL_STEPS if each == game and step.name == name)
    return [lesson.id for lesson in lessons_for_step(game, name, step.hint)]


def test_steps_offer_what_their_finished_function_uses():
    assert {"comprehension", "in"} <= set(offered("samegame", "remove_from_column"))
    assert {"random", "rounding", "lambda"} <= set(offered("samegame", "random_color"))
    assert {"recursion", "append"} <= set(offered("samegame", "group_at"))
    assert {"slices", "records"} <= set(offered("samegame", "undo"))
    assert {"division", "ifexp"} <= set(offered("samegame", "group_score"))
    assert {"comprehension", "summinmax"} <= set(offered("lightsout", "count_lit"))
    assert "enumerate" in offered("tictactoe", "empty_squares")


def test_steps_leave_out_what_their_function_doesnt_use():
    assert "comprehension" not in offered("samegame", "is_removable")
    assert "comprehension" not in offered("samegame", "random_color")
    assert "loops" not in offered("samegame", "neighbors_of")
    assert "recursion" not in offered("samegame", "has_moves")


def test_hints_count_only_when_they_mention_code():
    by_id = {lesson.id: lesson for lesson in LESSONS}
    assert by_id["anyall"] in lessons_for(None, "any(n > 3 for n in numbers) is True if one is.")
    assert by_id["anyall"] not in lessons_for(None, "Return True if any of them is lit.")
    assert by_id["loops"] in lessons_for(None, "Loop with for cell in cells: and return early.")
    assert by_id["loops"] not in lessons_for(None, "[cell for cell in cells if ...] keeps some.")


def test_most_steps_offer_something():
    empty = [f"{game}.{step.name}" for game, step in ALL_STEPS if not lessons_for_step(game, step.name, step.hint)]
    assert len(empty) < len(ALL_STEPS) / 10, empty


def found_in(source: str) -> set[str]:
    return features(ast.parse(source).body[0])


def test_features_names_syntax_calls_methods_and_operators():
    found = found_in("""
def f(items, cell):
    col, row = cell
    kept = [item for item in items if item not in items[1:]]
    kept.append(len(items) // 2)
    return kept[-1] if 0 <= col < 3 else None
""")
    assert {"a, b =", "ListComp", "not in", "[a:b]", ".append()", "len()", "//", "[-1]", "IfExp", "a < b < c"} <= found
    assert "recursion" not in found


def test_features_finds_a_function_that_calls_itself_even_inside_another():
    assert "recursion" in found_in("def f(n):\n    return f(n - 1)")
    assert "recursion" in found_in("def f(n):\n    def visit(m):\n        visit(m)\n    visit(n)")


def test_features_finds_records_and_copies():
    found = found_in("def f(ball, cells):\n    return replace(ball, x=1), Cell(col=1, row=2), [0] * 3, cells + [1], [*cells]")
    assert {"replace()", "Record(name=)", "[x] * n", "list + list", "Starred"} <= found


def test_a_lesson_can_be_found_from_parameters():
    function = ast.parse("def pick(items, random=random.random):\n    return items[0]").body[0]
    assert "random" in [lesson.id for lesson in lessons_for(function, "")]


def test_lessons_are_described_the_same_way():
    for lesson in LESSONS:
        assert isinstance(lesson, Lesson)
        assert lesson.label and lesson.title and lesson.group and lesson.explain
        assert all(isinstance(question, (CodeQuestion, PickQuestion)) for question in lesson.questions)
        assert 3 <= len(lesson.questions) <= 6
