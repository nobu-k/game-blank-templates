"""Runs every game's checks on the finished functions in games/<id>/game.py,
so these pass no matter how far a learner has got in learn/."""

from __future__ import annotations

import importlib
import inspect
import pkgutil
from pathlib import Path

import pytest

import learn

GAMES = sorted(info.name for info in pkgutil.iter_modules(learn.__path__) if info.ispkg)


def steps_of(game):
    return importlib.import_module(f"learn.{game}.steps").STEPS


def solution(game):
    return importlib.import_module(f"games.{game}.game")


def all_checks():
    for game in GAMES:
        for step in steps_of(game):
            for number, check in enumerate(step.checks(solution(game))):
                yield pytest.param(check, id=f"{game}.{step.name}.{number}")


@pytest.mark.parametrize("check", list(all_checks()))
def test_check_passes_on_the_solution(check):
    assert check.run() == check.expected


@pytest.mark.parametrize("game", GAMES)
def test_one_step_per_function_and_a_file_for_each(game):
    module = solution(game)
    functions = sorted(name for name, value in inspect.getmembers(module, inspect.isfunction) if value.__module__ == module.__name__)
    steps = steps_of(game)
    assert sorted(step.name for step in steps) == functions
    folder = Path(learn.__file__).parent / game
    for step in steps:
        assert (folder / step.file).exists(), step.file
        learner = importlib.import_module(f"learn.{game}")
        assert hasattr(learner, step.name), f"learn/{game}/__init__.py doesn't export {step.name}"
