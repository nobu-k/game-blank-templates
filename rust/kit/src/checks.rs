//! The checks that tell a learner whether a step works, and how they're run.

use std::cell::{Cell, RefCell};
use std::fmt::Debug;
use std::panic::{self, AssertUnwindSafe, PanicHookInfo};
use std::sync::Once;

/// One call of a learner's function, with the answer it should give.
pub struct Check {
    pub call: String,
    /// Extra things to show with the call, such as the board it's about.
    pub context: Vec<(String, String)>,
    pub expected: String,
    run: Box<dyn Fn() -> String>,
}

impl Check {
    /// A check whose result is turned into text by describe.
    pub fn new<T: 'static>(
        call: impl Into<String>,
        run: impl Fn() -> T + 'static,
        expected: impl Into<String>,
        describe: impl Fn(&T) -> String + 'static,
    ) -> Check {
        Check { call: call.into(), context: Vec::new(), expected: expected.into(), run: Box::new(move || describe(&run())) }
    }

    pub fn with_context(mut self, label: impl Into<String>, text: impl Into<String>) -> Check {
        self.context.push((label.into(), text.into()));
        self
    }

    /// Runs the learner's code and describes what it returned.
    pub fn run(&self) -> String {
        (self.run)()
    }
}

/// A check whose result is shown the way Rust prints it with {:?}.
pub fn check<T: Debug + 'static>(call: impl Into<String>, run: impl Fn() -> T + 'static, expected: impl Into<String>) -> Check {
    Check::new(call, run, expected, |value| format!("{value:?}"))
}

/// One function to write. R is the game's table of functions, such as samegame::Rules.
pub struct Step<R> {
    pub name: &'static str,
    /// The file to open, in the learner's src folder.
    pub file: &'static str,
    pub goal: &'static str,
    pub hint: &'static str,
    /// What to try in the game once the step works.
    pub try_it: &'static str,
    pub checks: fn(R) -> Vec<Check>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Returned(String),
    Panicked(String),
    /// The whole program stopped: a stack overflow, or a loop that never ended.
    Stopped(String),
    NotRun,
}

pub struct CheckResult {
    pub call: String,
    pub context: Vec<(String, String)>,
    pub expected: String,
    pub outcome: Outcome,
}

impl CheckResult {
    pub fn passed(&self) -> bool {
        matches!(&self.outcome, Outcome::Returned(got) if *got == self.expected)
    }

    /// What the learner's code did, as text.
    pub fn got(&self) -> String {
        match &self.outcome {
            Outcome::Returned(got) => got.clone(),
            Outcome::Panicked(message) => format!("your code panicked at {message}"),
            Outcome::Stopped(message) => message.clone(),
            Outcome::NotRun => "not checked yet".into(),
        }
    }
}

pub struct StepResult {
    pub name: &'static str,
    pub file: &'static str,
    pub goal: &'static str,
    pub hint: &'static str,
    pub try_it: &'static str,
    pub checks: Vec<CheckResult>,
}

impl StepResult {
    pub fn passed(&self) -> bool {
        self.checks.iter().all(CheckResult::passed)
    }
}

pub struct Progress {
    pub steps: Vec<StepResult>,
    /// Set when the learner's code stopped the whole program while being checked.
    pub stopped: Option<String>,
}

impl Progress {
    /// How many steps in a row work, from the first.
    pub fn finished(&self) -> usize {
        self.steps.iter().take_while(|step| step.passed()).count()
    }

    /// The steps and their checks with outcome(step, check, &check) filled in.
    pub fn build<R: Copy>(steps: &[Step<R>], rules: R, mut outcome: impl FnMut(usize, usize, &Check) -> Outcome) -> Progress {
        let steps = steps
            .iter()
            .enumerate()
            .map(|(step_index, step)| StepResult {
                name: step.name,
                file: step.file,
                goal: step.goal,
                hint: step.hint,
                try_it: step.try_it,
                checks: (step.checks)(rules)
                    .iter()
                    .enumerate()
                    .map(|(index, check)| CheckResult {
                        call: check.call.clone(),
                        context: check.context.clone(),
                        expected: check.expected.clone(),
                        outcome: outcome(step_index, index, check),
                    })
                    .collect(),
            })
            .collect();
        Progress { steps, stopped: None }
    }
}

/// Runs every check right here. Panics are caught; a stack overflow or a loop
/// that never ends is not, which is why learning mode checks in another process.
pub fn measure<R: Copy>(steps: &[Step<R>], rules: R) -> Progress {
    Progress::build(steps, rules, |_, _, check| match catch_quietly(|| check.run()) {
        Ok(got) => Outcome::Returned(got),
        Err(message) => Outcome::Panicked(message),
    })
}

thread_local! {
    static LAST_PANIC: RefCell<Option<String>> = const { RefCell::new(None) };
    static QUIET: Cell<bool> = const { Cell::new(false) };
}

/// Remembers each panic's message so it can be shown in the window.
pub fn install_panic_hook() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let default = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            LAST_PANIC.with(|last| *last.borrow_mut() = Some(describe_panic(info)));
            if !QUIET.with(Cell::get) {
                default(info);
            }
        }));
    });
}

fn describe_panic(info: &PanicHookInfo) -> String {
    let payload = info.payload();
    let message = payload
        .downcast_ref::<&str>()
        .map(|text| text.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic".into());
    match info.location() {
        Some(location) => format!("{}:{}\n{message}", location.file(), location.line()),
        None => message,
    }
}

/// Runs f, and turns a panic into its message: the file, the line, and what happened.
pub fn catch<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    install_panic_hook();
    panic::catch_unwind(AssertUnwindSafe(f))
        .map_err(|_| LAST_PANIC.with(|last| last.borrow_mut().take()).unwrap_or_else(|| "a panic".into()))
}

/// Like catch, without printing the panic.
pub fn catch_quietly<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    let was = QUIET.with(|quiet| quiet.replace(true));
    let result = catch(f);
    QUIET.with(|quiet| quiet.set(was));
    result
}

/// For tests: every check of every step passes with these rules.
pub fn assert_all_pass<R: Copy>(steps: &[Step<R>], rules: R) {
    let progress = measure(steps, rules);
    for step in &progress.steps {
        for check in &step.checks {
            assert!(check.passed(), "{}: {}\nexpected:\n{}\ngot:\n{}", step.name, check.call, check.expected, check.got());
        }
    }
}
