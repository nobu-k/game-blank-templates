"""For people adding games, not for learners.

Every step file in learn/ must still hold its starter, and every starter must
fail at least one check, so each step has something to fix:

    python check_starters.py

This fails, as it should, once a learner has solved a step.
"""

from __future__ import annotations

import importlib
import os
import pkgutil

os.environ.setdefault("PYGAME_HIDE_SUPPORT_PROMPT", "1")

import learn  # noqa: E402
from games.shared.checks import measure  # noqa: E402


def main() -> None:
    games = sorted(info.name for info in pkgutil.iter_modules(learn.__path__) if info.ispkg)
    solved = []
    count = 0
    for game in games:
        steps = importlib.import_module(f"learn.{game}.steps").STEPS
        rules = importlib.import_module(f"learn.{game}")
        for result in measure(steps, rules).steps:
            count += 1
            if result.passed:
                solved.append(f"learn/{game}/{result.step.file}")
    if solved:
        print("These steps pass every check already: put their starters back.")
        for path in solved:
            print(" ", path)
        raise SystemExit(1)
    print(f"All {count} starters in {len(games)} games fail at least one check.")


if __name__ == "__main__":
    main()
