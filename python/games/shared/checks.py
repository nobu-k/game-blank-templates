"""The pieces every game's learn/<id>/steps.py is made of, and how they're run."""

from __future__ import annotations

from dataclasses import dataclass, field
from types import ModuleType
from typing import Any, Callable


@dataclass
class Check:
    #: The call as the learner would write it, such as "tile_at(board, Cell(1, 0))".
    call: str
    expected: str
    #: Makes the call and describes the result the same way as expected.
    run: Callable[[], str]
    #: What the call is about, such as a drawing of the board, as (label, text) pairs.
    context: list[tuple[str, str]] = field(default_factory=list)


@dataclass
class Step:
    #: The function the learner writes, as named in games/<id>/game.py.
    name: str
    #: The file to open, in the game's folder in learn/.
    file: str
    #: What to do, in one sentence.
    goal: str
    hint: str
    #: What is new in the game once this step works.
    try_it: str
    #: Makes the checks for the given module of functions.
    checks: Callable[[ModuleType], list[Check]]


def check(
    call: str,
    run: Callable[[], Any],
    expected: str,
    describe: Callable[[Any], str] = repr,
    context: list[tuple[str, str]] | None = None,
) -> Check:
    """A check that calls run and compares describe(result) with expected."""

    def described() -> str:
        result = run()
        return "None" if result is None else describe(result)

    return Check(call, expected, described, context or [])


@dataclass
class CheckResult:
    check: Check
    got: str
    passed: bool


@dataclass
class StepResult:
    step: Step
    checks: list[CheckResult]

    @property
    def passed(self) -> bool:
        return all(result.passed for result in self.checks)


@dataclass
class Progress:
    steps: list[StepResult]

    @property
    def finished(self) -> int:
        """How many steps from the start pass all their checks."""
        for index, step in enumerate(self.steps):
            if not step.passed:
                return index
        return len(self.steps)


def describe_error(error: BaseException) -> str:
    return f"{type(error).__name__}: {error}"


def run_check(check: Check) -> CheckResult:
    try:
        got = check.run()
    except RecursionError:
        got = "RecursionError: the function kept calling itself and never stopped"
    except Exception as error:  # A learner's code can raise anything.
        got = describe_error(error)
    return CheckResult(check, got, got == check.expected)


def measure(steps: list[Step], rules: ModuleType) -> Progress:
    results = []
    for step in steps:
        try:
            checks = step.checks(rules)
        except Exception as error:
            failing = Check(f"{step.name}(...)", "a working function", lambda error=error: describe_error(error))
            checks = [failing]
        results.append(StepResult(step, [run_check(check) for check in checks]))
    return Progress(results)
