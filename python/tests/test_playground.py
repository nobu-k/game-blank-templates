"""games/shared/playground.py: how the playground and the quizzes run code."""

from games.shared.playground import CRASH, TOO_LONG, Running, answer_of, run


def test_gives_the_value_of_the_last_line_as_python_writes_it():
    assert run("a = 2\na * 3").value == "6"
    assert run("'hi'").value == "'hi'"
    assert run("[1, 'a', None]").value == "[1, 'a', None]"


def test_takes_a_last_line_spread_over_several_lines():
    assert run("xs = [1, 2]\n[\n    x * 2\n    for x in xs\n]").value == "[2, 4]"


def test_shows_records_the_way_python_writes_them():
    code = "from dataclasses import dataclass\n\n@dataclass(frozen=True)\nclass Cell:\n    col: int\n    row: int\n\nCell(1, 2)"
    assert run(code).value == "Cell(col=1, row=2)"


def test_collects_what_print_prints():
    outcome = run("print('hi', [1])\nprint(2)\n3")
    assert outcome.printed == ("hi [1]", "2")
    assert outcome.value == "3"


def test_has_no_value_when_the_last_line_is_not_an_expression():
    assert run("total = 0\nfor n in [1, 2]:\n    total += n").value is None
    # A print() at the end would only add a None.
    assert run("print('hi')").value is None


def test_reports_a_crash_with_its_line():
    outcome = run("x = 1\nNone.color")
    assert outcome.error.startswith("AttributeError")
    assert "(line 2)" in outcome.error
    assert answer_of("None.color") == CRASH


def test_reports_code_it_cannot_read():
    assert "understands" in run("x = = 1").error


def test_explains_a_function_that_never_stops_calling_itself():
    assert "kept calling itself" in run("def f(n):\n    return f(n)\n\nf(1)").error


def test_stops_a_loop_that_never_ends():
    assert run("while True:\n    pass", timeout=0.5).error == TOO_LONG


def test_gives_no_value_to_code_without_one():
    assert answer_of("x = 1") == "no value"


def test_runs_in_the_background():
    running = Running("1 + 1")
    assert running.wait().value == "2"
