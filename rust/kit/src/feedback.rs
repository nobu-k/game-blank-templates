//! What the last save changed. Saving a step file rebuilds the program and
//! starts it again, so before it restarts, learning mode hands a snapshot of
//! the results to the new program, which compares it with its own.

use crate::checks::Progress;

/// The environment variable that takes the snapshot to the restarted program.
/// The very first start has none, so it says nothing.
pub const VARIABLE: &str = "KIT_RESULTS_BEFORE";

/// What learning mode remembers about the results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    /// How many steps from the start pass.
    pub finished: usize,
    /// How many checks of the step after those pass.
    pub passed: usize,
    /// A fingerprint of what the learner's function gave in each of that
    /// step's checks: it changes when any of the results does.
    pub results: u64,
}

/// What changed since the last snapshot. Steps count from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feedback {
    /// Steps from up to, not including, to pass now.
    Passed { from: usize, to: usize },
    /// Steps that passed before don't any more: to is the first of them.
    Broke { from: usize, to: usize },
    /// The same step, with more of its checks passing.
    Closer { before: usize, passed: usize },
    /// The same step, with fewer of its checks passing.
    Further { before: usize, passed: usize },
    /// The same step and checks. changed: whether any result is different.
    Same { passed: usize, changed: bool },
}

/// Compares the results before a save with the ones after it. Nothing the
/// first time, and nothing more once every step passes.
pub fn compare(before: Option<Snapshot>, now: Snapshot, steps: usize) -> Option<Feedback> {
    let before = before?;
    if now.finished > before.finished {
        return Some(Feedback::Passed { from: before.finished, to: now.finished });
    }
    if now.finished < before.finished {
        return Some(Feedback::Broke { from: before.finished, to: now.finished });
    }
    if now.finished == steps {
        return None;
    }
    if now.passed > before.passed {
        return Some(Feedback::Closer { before: before.passed, passed: now.passed });
    }
    if now.passed < before.passed {
        return Some(Feedback::Further { before: before.passed, passed: now.passed });
    }
    Some(Feedback::Same { passed: now.passed, changed: now.results != before.results })
}

impl Snapshot {
    pub fn of(progress: &Progress) -> Snapshot {
        let finished = progress.finished();
        let checks = progress.steps.get(finished).map(|step| step.checks.as_slice()).unwrap_or_default();
        // FNV-1a: the same text gives the same number in every build.
        let mut results: u64 = 0xcbf2_9ce4_8422_2325;
        for check in checks {
            for byte in check.got().bytes().chain([0]) {
                results = (results ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
            }
        }
        Snapshot { finished, passed: checks.iter().filter(|check| check.passed()).count(), results }
    }

    /// Three numbers with spaces between, for VARIABLE.
    pub fn to_text(self) -> String {
        format!("{} {} {}", self.finished, self.passed, self.results)
    }

    /// A snapshot read back from to_text, or None if it doesn't look like one.
    pub fn from_text(text: &str) -> Option<Snapshot> {
        let mut numbers = text.split(' ');
        let snapshot = Snapshot {
            finished: numbers.next()?.parse().ok()?,
            passed: numbers.next()?.parse().ok()?,
            results: numbers.next()?.parse().ok()?,
        };
        numbers.next().is_none().then_some(snapshot)
    }
}

/// What changed since the program before this one, which left its snapshot in
/// VARIABLE when it restarted.
pub fn since_restart(progress: &Progress) -> Option<Feedback> {
    let before = std::env::var(VARIABLE).ok().and_then(|text| Snapshot::from_text(&text));
    compare(before, Snapshot::of(progress), progress.steps.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(finished: usize, passed: usize) -> Snapshot {
        Snapshot { finished, passed, results: 1 }
    }

    #[test]
    fn says_nothing_the_first_time() {
        assert_eq!(compare(None, at(2, 1), 5), None);
    }

    #[test]
    fn tells_which_steps_pass_now() {
        assert_eq!(compare(Some(at(2, 1)), at(3, 0), 5), Some(Feedback::Passed { from: 2, to: 3 }));
        assert_eq!(compare(Some(at(2, 1)), at(5, 0), 5), Some(Feedback::Passed { from: 2, to: 5 }));
    }

    #[test]
    fn tells_when_a_step_that_passed_fails_again() {
        assert_eq!(compare(Some(at(3, 0)), at(1, 2), 5), Some(Feedback::Broke { from: 3, to: 1 }));
    }

    #[test]
    fn counts_the_checks_of_the_same_step() {
        assert_eq!(compare(Some(at(2, 1)), at(2, 3), 5), Some(Feedback::Closer { before: 1, passed: 3 }));
        assert_eq!(compare(Some(at(2, 3)), at(2, 0), 5), Some(Feedback::Further { before: 3, passed: 0 }));
    }

    #[test]
    fn tells_whether_the_results_changed_at_all() {
        assert_eq!(compare(Some(at(2, 1)), at(2, 1), 5), Some(Feedback::Same { passed: 1, changed: false }));
        let other = Snapshot { results: 2, ..at(2, 1) };
        assert_eq!(compare(Some(at(2, 1)), other, 5), Some(Feedback::Same { passed: 1, changed: true }));
    }

    #[test]
    fn says_nothing_more_once_every_step_passes() {
        assert_eq!(compare(Some(at(5, 0)), at(5, 0), 5), None);
    }

    #[test]
    fn writes_a_snapshot_and_reads_it_back() {
        let snapshot = Snapshot { finished: 3, passed: 2, results: u64::MAX };
        assert_eq!(Snapshot::from_text(&snapshot.to_text()), Some(snapshot));
        for text in ["", "3", "3 2", "3 2 x", "3 2 1 0", "-1 2 3"] {
            assert_eq!(Snapshot::from_text(text), None, "{text:?}");
        }
    }

    #[test]
    fn takes_a_snapshot_of_the_first_step_that_fails() {
        use crate::checks::{Step, check, measure};
        let steps = vec![
            Step { name: "one", file: "", goal: "", hint: "", try_it: "", checks: |_: ()| vec![check("1", || 1, "1")] },
            Step {
                name: "two",
                file: "",
                goal: "",
                hint: "",
                try_it: "",
                checks: |_: ()| vec![check("2", || 2, "2"), check("3", || 0, "3"), check("4", || 0, "4")],
            },
        ];
        let snapshot = Snapshot::of(&measure(&steps, ()));
        assert_eq!((snapshot.finished, snapshot.passed), (1, 1));
        assert_eq!(snapshot, Snapshot::of(&measure(&steps, ())), "the same results give the same fingerprint");
    }
}
