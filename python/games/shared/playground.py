"""Runs a piece of code the way the quizzes and the playground show it: what
print() printed, and the value of the last line, written as Python writes it
(repr), so that 3 and '3' look different.

The code runs in a Python process of its own (playground_child.py), so that
a loop that never ends can be stopped after a while, and nothing it does can
change the game.
"""

from __future__ import annotations

import json
import subprocess
import sys
import threading
from dataclasses import dataclass
from pathlib import Path

#: How the quizzes write an answer that is a crash.
CRASH = "an error"
#: Seconds before code that is still running gets stopped.
TIMEOUT = 2.0
TOO_LONG = "This took too long, so it was stopped. Is there a loop that never ends?"
CHILD = Path(__file__).with_name("playground_child.py")


@dataclass(frozen=True)
class Outcome:
    """What running a piece of code gave."""

    #: The lines print() printed.
    printed: tuple[str, ...] = ()
    #: The value of the last line, written as Python writes it, if the last
    #: line is an expression such as items[0] (and not, say, x = 1).
    value: str | None = None
    #: What went wrong, if it didn't run to the end.
    error: str | None = None


def run(code: str, timeout: float = TIMEOUT) -> Outcome:
    """Runs code and says what it gave. Takes a moment: a new Python starts."""
    try:
        done = subprocess.run(
            [sys.executable, "-I", str(CHILD)],
            input=code,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=timeout,
            # On Windows, without a console window popping up.
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        )
    except subprocess.TimeoutExpired:
        return Outcome(error=TOO_LONG)
    except OSError as error:
        return Outcome(error=f"Python couldn't start to run this: {error}")
    try:
        data = json.loads(done.stdout)
    except ValueError:
        lines = done.stderr.strip().splitlines()
        return Outcome(error=lines[-1] if lines else "Something went wrong, and the code stopped.")
    return Outcome(tuple(data["printed"]), data["value"], data["error"])


def answer_of(code: str) -> str:
    """The answer a quiz expects for code: the value of its last line, or
    CRASH. Code whose last line has no value gives "no value"."""
    outcome = run(code)
    if outcome.error is not None:
        return CRASH
    return outcome.value if outcome.value is not None else "no value"


class Running:
    """Runs code in the background, so the window keeps drawing meanwhile:
    outcome is None until it is done."""

    def __init__(self, code: str, timeout: float = TIMEOUT) -> None:
        self.code = code
        self.outcome: Outcome | None = None
        self.thread = threading.Thread(target=self._run, args=(timeout,), daemon=True)
        self.thread.start()

    def _run(self, timeout: float) -> None:
        self.outcome = run(self.code, timeout)

    def wait(self) -> Outcome | None:
        self.thread.join()
        return self.outcome
