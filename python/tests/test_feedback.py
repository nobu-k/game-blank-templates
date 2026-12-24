"""games/shared/feedback.py: what the guide says a save changed."""

from games.shared.checks import Check, CheckResult, Progress, Step, StepResult
from games.shared.feedback import Broke, Closer, Further, Passed, Same, Snapshot, compare, snapshot_of


def at(finished, passed, results=("a", "b")):
    return Snapshot(finished, passed, tuple(results))


def test_says_nothing_the_first_time():
    assert compare(None, at(2, 1), 5) is None


def test_tells_which_steps_pass_now():
    assert compare(at(2, 1), at(3, 0), 5) == Passed(2, 3)
    assert compare(at(2, 1), at(5, 0), 5) == Passed(2, 5)


def test_tells_when_a_step_that_passed_fails_again():
    assert compare(at(3, 0), at(1, 2), 5) == Broke(3, 1)


def test_counts_the_checks_of_the_same_step():
    assert compare(at(2, 1), at(2, 3), 5) == Closer(1, 3)
    assert compare(at(2, 3), at(2, 0), 5) == Further(3, 0)


def test_tells_whether_the_results_changed_at_all():
    assert compare(at(2, 1), at(2, 1), 5) == Same(1, changed=False)
    assert compare(at(2, 1), at(2, 1, ["a", "c"]), 5) == Same(1, changed=True)


def test_says_nothing_more_once_every_step_passes():
    assert compare(at(5, 0, []), at(5, 0, []), 5) is None


def step_with(*results):
    step = Step("f", "step01_f.py", "Goal.", "Hint.", "Try it.", lambda rules: [])
    checks = [CheckResult(Check("f()", "1", lambda: got), got, passed) for got, passed in results]
    return StepResult(step, checks)


def test_a_snapshot_holds_the_results_of_the_step_to_do_now():
    progress = Progress([step_with(("1", True)), step_with(("1", True), ("0", False), ("2", True))])
    assert snapshot_of(progress) == Snapshot(1, 2, ("1", "0", "2"))


def test_a_snapshot_of_a_finished_game_has_no_results():
    assert snapshot_of(Progress([step_with(("1", True))])) == Snapshot(1, 0, ())
