//! Learning mode: the game runs on the learner's functions, with the guide beside it.
//!
//! Before the window opens, the checks run in a second copy of this program,
//! so a function that never stops can't take the window down with it. When a
//! step file is saved, the learner's crate is rebuilt, and the program starts
//! again with the new code.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant, SystemTime};

use eframe::egui::{self, Align2, CentralPanel, Event, Frame, Margin, SidePanel, Stroke, pos2, vec2};

use crate::checks::{self, Outcome, Progress, Step};
use crate::feedback::{self, Feedback, Snapshot};
use crate::guide::{Guide, Status};
use crate::shell::{Game, Meta};
use crate::{storage, theme, ui};

const CHILD_FLAG: &str = "--run-checks-for-learning-mode";
const CHECK_TIME_LIMIT: Duration = Duration::from_secs(10);

/// The workspace folder, the one with the top Cargo.toml.
pub(crate) fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("kit is inside the workspace").to_path_buf()
}

/// Everything learning mode needs to know about a game.
pub struct Setup<R: Copy + 'static> {
    pub meta: Meta,
    /// The learner's crate, from the workspace folder, such as "learn/samegame".
    pub folder: &'static str,
    /// The learner's package, such as "samegame-learn".
    pub package: &'static str,
    pub steps: Vec<Step<R>>,
    /// The learner's functions.
    pub rules: R,
    pub make: fn(R) -> Box<dyn Game>,
}

/// Runs learning mode. The learner crate's main is just a call to this.
pub fn run<R: Copy + 'static>(setup: Setup<R>) -> eframe::Result {
    checks::install_panic_hook();
    let exe = program();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == CHILD_FLAG) {
        run_checks_for_parent(&setup);
        std::process::exit(0);
    }
    let progress = measure_in_child(&setup, exe);
    if args.iter().any(|arg| arg == "--check-starters") {
        // For people adding games: every step file should still hold a
        // starter that fails at least one check.
        let solved: Vec<_> = progress.steps.iter().filter(|step| step.passed()).collect();
        for step in &solved {
            println!("{}/src/{} passes every check already: put its starter back.", setup.folder, step.file);
        }
        if !solved.is_empty() || progress.stopped.is_some() {
            std::process::exit(1);
        }
        println!("All {} starters in {} fail at least one check.", progress.steps.len(), setup.folder);
        std::process::exit(0);
    }
    if args.iter().any(|arg| arg == "--check") {
        print!("{}", describe_progress(&setup, &progress));
        std::process::exit(0);
    }

    // What the save that started this program changed, if one did.
    let feedback = feedback::since_restart(&progress);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(format!("{} – learning mode", setup.meta.title))
            .with_inner_size([1440.0, 860.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        setup.package,
        options,
        Box::new(move |cc| Ok(Box::new(LearnApp::new(&cc.egui_ctx, setup, progress, true).with_feedback(feedback)))),
    )
}

/// This program's file, looked up before a rebuild replaces it.
fn program() -> &'static Path {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    PROGRAM.get_or_init(|| std::env::current_exe().expect("can't find this program's file"))
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n")
}

fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match (c, c == '\\') {
            (_, true) => match chars.next() {
                Some('n') => out.push('\n'),
                Some(other) => out.push(other),
                None => {}
            },
            (c, false) => out.push(c),
        }
    }
    out
}

/// In the second copy: runs each check and reports on stdout, one line at a time.
fn run_checks_for_parent<R: Copy>(setup: &Setup<R>) {
    let mut out = std::io::stdout().lock();
    for (step_index, step) in setup.steps.iter().enumerate() {
        for (index, check) in (step.checks)(setup.rules).iter().enumerate() {
            let _ = writeln!(out, "run {step_index} {index}");
            let _ = out.flush();
            let line = match checks::catch_quietly(|| check.run()) {
                Ok(got) => format!("got {step_index} {index} {}", escape(&got)),
                Err(message) => format!("panic {step_index} {index} {}", escape(&message)),
            };
            let _ = writeln!(out, "{line}");
            let _ = out.flush();
        }
    }
}

/// Runs the checks in a second copy of the program exe (a learner crate's
/// program) and reads what it reports.
pub fn measure_in_child<R: Copy>(setup: &Setup<R>, exe: &Path) -> Progress {
    let child = Command::new(exe).arg(CHILD_FLAG).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
    let Ok(mut child) = child else { return checks::measure(&setup.steps, setup.rules) };
    let stdout = child.stdout.take().expect("piped");
    let mut stderr = child.stderr.take().expect("piped");
    let reader = std::thread::spawn(move || BufReader::new(stdout).lines().map_while(Result::ok).collect::<Vec<_>>());
    let errors = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text);
        text
    });

    let deadline = Instant::now() + CHECK_TIME_LIMIT;
    let finished = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status.success()),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let lines = reader.join().unwrap_or_default();
    let errors = errors.join().unwrap_or_default();

    let mut outcomes = HashMap::new();
    let mut running = None;
    for line in &lines {
        let mut parts = line.splitn(4, ' ');
        let (Some(kind), Some(step), Some(index)) = (parts.next(), parts.next(), parts.next()) else { continue };
        let (Ok(step), Ok(index)) = (step.parse::<usize>(), index.parse::<usize>()) else { continue };
        let rest = unescape(parts.next().unwrap_or(""));
        match kind {
            "run" => running = Some((step, index)),
            "got" => {
                outcomes.insert((step, index), Outcome::Returned(rest));
                running = None;
            }
            "panic" => {
                outcomes.insert((step, index), Outcome::Panicked(rest));
                running = None;
            }
            _ => {}
        }
    }

    let stopped = match finished {
        Some(true) => None,
        None => Some(
            "Your code ran for more than 10 seconds without finishing. Is there a loop that never ends?".to_owned(),
        ),
        Some(false) if errors.contains("overflowed its stack") => Some(
            "Stack overflow: a function called itself so many times that Rust ran out of room. Does a function keep calling itself without ever stopping?"
                .to_owned(),
        ),
        Some(false) => Some(format!("Your code stopped the program:\n{}", last_lines(&errors, 6))),
    };
    if let (Some(message), Some(place)) = (&stopped, running) {
        outcomes.insert(place, Outcome::Stopped(message.clone()));
    }
    let mut progress = Progress::build(&setup.steps, setup.rules, |step, index, _| {
        outcomes.remove(&(step, index)).unwrap_or(Outcome::NotRun)
    });
    progress.stopped = stopped;
    progress
}

fn last_lines(text: &str, count: usize) -> String {
    let lines: Vec<&str> = text.lines().filter(|line| !line.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(count)..].join("\n")
}

/// The same as the guide, for a terminal: what --check prints.
pub fn describe_progress<R: Copy>(setup: &Setup<R>, progress: &Progress) -> String {
    let done = progress.finished();
    let mut out = format!("{done} of {} steps done\n", progress.steps.len());
    let Some(step) = progress.steps.get(done) else {
        out.push_str("\nYou built it! The rules of this game now run on your code.\n");
        return out;
    };
    out.push_str(&format!("\nStep {}: {}\n{}\nOpen {}/src/{}\n\n", done + 1, step.name, step.goal, setup.folder, step.file));
    for check in &step.checks {
        out.push_str(&format!("  {}  {}\n", if check.passed() { "Pass" } else { "Fail" }, check.call));
    }
    if let Some(failed) = step.checks.iter().find(|check| !check.passed()) {
        for (label, text) in failed.context.iter().cloned().chain([
            ("should be".to_owned(), failed.expected.clone()),
            ("your result".to_owned(), failed.got()),
        ]) {
            out.push_str(&format!("\n{label}:\n"));
            for line in text.lines() {
                out.push_str(&format!("    {line}\n"));
            }
        }
    }
    out
}

enum Build {
    Idle,
    Running(Receiver<Result<(), String>>),
    Failed(String),
}

pub struct LearnApp<R: Copy + 'static> {
    setup: Setup<R>,
    progress: Progress,
    game: Option<Box<dyn Game>>,
    crash: Option<String>,
    guide: Guide,
    watch: bool,
    seen: Option<u64>,
    last_look: Instant,
    build: Build,
}

impl<R: Copy + 'static> LearnApp<R> {
    /// watch: rebuild and restart when a step file is saved.
    pub fn new(ctx: &egui::Context, setup: Setup<R>, progress: Progress, watch: bool) -> Self {
        ui::setup(ctx);
        storage::use_learning_file();
        checks::install_panic_hook();
        let (game, crash) = if progress.stopped.is_some() {
            (None, None)
        } else {
            match checks::catch(|| (setup.make)(setup.rules)) {
                Ok(game) => (Some(game), None),
                Err(message) => (None, Some(message)),
            }
        };
        let seen = if watch { Some(fingerprint(&workspace().join(setup.folder).join("src"))) } else { None };
        let guide = Guide::new(setup.meta.id);
        LearnApp { setup, progress, game, crash, guide, watch, seen, last_look: Instant::now(), build: Build::Idle }
    }

    /// Tells the learner what the save that started this program changed.
    pub fn with_feedback(mut self, feedback: Option<Feedback>) -> Self {
        self.guide.set_feedback(feedback);
        self
    }

    /// Runs the checks here, without a second process. For tests and screenshots.
    pub fn measured(ctx: &egui::Context, setup: Setup<R>) -> Self {
        let progress = checks::measure(&setup.steps, setup.rules);
        Self::new(ctx, setup, progress, false)
    }

    pub fn progress(&self) -> &Progress {
        &self.progress
    }

    /// The window with the lessons and quizzes.
    pub fn quizzes(&mut self) -> &mut crate::quiz::Quizzes {
        &mut self.guide.quizzes
    }

    fn look_for_changes(&mut self) {
        if !self.watch || self.last_look.elapsed() < Duration::from_millis(400) {
            return;
        }
        self.last_look = Instant::now();
        let now = fingerprint(&workspace().join(self.setup.folder).join("src"));
        if Some(now) != self.seen && !matches!(self.build, Build::Running(_)) {
            self.seen = Some(now);
            self.build = Build::Running(start_build(self.setup.package));
        }
        if let Build::Running(done) = &self.build {
            match done.try_recv() {
                Ok(Ok(())) => restart(Snapshot::of(&self.progress)),
                Ok(Err(errors)) => self.build = Build::Failed(errors),
                Err(_) => {}
            }
        }
    }
}

impl<R: Copy + 'static> eframe::App for LearnApp<R> {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.look_for_changes();
        if self.watch {
            ctx.request_repaint_after(Duration::from_millis(400));
        }

        let status = match &self.build {
            Build::Idle => Status::Ready,
            Build::Running(_) => Status::Building,
            Build::Failed(errors) => Status::BuildFailed(errors),
        };
        let folder = format!("{}/src", self.setup.folder);
        SidePanel::right("guide")
            .exact_width(420.0)
            .resizable(false)
            .frame(Frame::new().fill(theme::CONTROL).stroke(Stroke::new(1.0, theme::CONTROL_EDGE)))
            .show(ctx, |ui| self.guide.ui(ui, &folder, &self.progress, status));

        // While the quiz window is open, keys are for it, not for the game.
        if self.guide.quizzes.is_open() {
            ctx.input_mut(|input| {
                input.events.retain(|event| !matches!(event, Event::Key { .. } | Event::Text(_)));
                input.keys_down.clear();
            });
        }

        let game = CentralPanel::default().frame(Frame::new().fill(theme::PAGE).inner_margin(Margin::same(8))).show(ctx, |ui| {
            if let Some(message) = &self.progress.stopped {
                stopped_screen(ui, "Your code stopped the program", message);
            } else if let Some(message) = &self.crash {
                stopped_screen(ui, "The game crashed", message);
            } else if let Some(game) = &mut self.game
                && let Err(message) = checks::catch(|| game.ui(ui))
            {
                self.crash = Some(message);
                self.game = None;
            }
        });
        self.guide.toast(ctx, game.response.rect, &self.progress);
    }
}

fn stopped_screen(ui: &mut egui::Ui, title: &str, message: &str) {
    let rect = ui.max_rect();
    let width = rect.width().min(560.0);
    let left = rect.center().x - width / 2.0;
    let painter = ui.painter();
    let top = rect.center().y - 90.0;
    painter.text(pos2(left, top), Align2::LEFT_BOTTOM, title, ui::bold(30.0), theme::TEXT);
    let galley = painter.layout(message.to_owned(), ui::mono(14.0), theme::TEXT, width - 32.0);
    let box_rect = egui::Rect::from_min_size(pos2(left, top + 16.0), vec2(width, galley.size().y + 28.0));
    painter.rect_filled(box_rect, 10.0, theme::CONTROL);
    painter.galley(box_rect.min + vec2(16.0, 14.0), galley, theme::TEXT);
    ui::wrapped(
        painter,
        pos2(left, box_rect.bottom() + 16.0),
        "That happens to everyone. Fix the function you're working on and save it: the game is rebuilt and starts again by itself.",
        ui::regular(16.0),
        theme::TEXT,
        width,
    );
}

/// Changes whenever a file in folder is saved.
fn fingerprint(folder: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(entries) = std::fs::read_dir(folder) {
        for entry in entries.flatten() {
            let modified = entry.metadata().and_then(|meta| meta.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
            let nanos = modified.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0);
            let name: u64 = entry.file_name().to_string_lossy().bytes().map(u64::from).sum();
            total = total.wrapping_add(nanos.wrapping_mul(31).wrapping_add(name));
        }
    }
    total
}

/// Builds the learner's crate in the background. Sends Ok when it built, or the errors.
fn start_build(package: &'static str) -> Receiver<Result<(), String>> {
    let (send, receive) = mpsc::channel();
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let release = program().parent().and_then(|folder| folder.file_name()).is_some_and(|name| name == "release");
    std::thread::spawn(move || {
        move_program_aside();
        let mut command = Command::new(cargo);
        command.args(["build", "--package", package, "--message-format", "short", "--color", "never"]);
        if release {
            command.arg("--release");
        }
        let result = match command.current_dir(workspace()).output() {
            Ok(output) if output.status.success() => Ok(()),
            Ok(output) => Err(summarize(&String::from_utf8_lossy(&output.stderr))),
            Err(error) => Err(format!("Couldn't run cargo: {error}")),
        };
        if result.is_err() {
            put_program_back();
        }
        let _ = send.send(result);
    });
    receive
}

/// The errors from cargo's output, without the noise.
fn summarize(output: &str) -> String {
    let errors: Vec<&str> = output
        .lines()
        .filter(|line| line.contains(": error") || (line.starts_with("error") && !line.starts_with("error: could not compile")))
        .take(10)
        .collect();
    if errors.is_empty() { last_lines(output, 12) } else { errors.join("\n") }
}

// Windows can't replace a program while it runs, but it can rename it.
#[cfg(windows)]
fn move_program_aside() {
    let old = program().with_extension("old.exe");
    let _ = std::fs::remove_file(&old);
    let _ = std::fs::rename(program(), &old);
}

#[cfg(windows)]
fn put_program_back() {
    if !program().exists() {
        let _ = std::fs::rename(program().with_extension("old.exe"), program());
    }
}

#[cfg(not(windows))]
fn move_program_aside() {}

#[cfg(not(windows))]
fn put_program_back() {}

/// Starts the freshly built program in place of this one, and tells it the
/// results from before, so that it can say what the save changed.
fn restart(before: Snapshot) -> ! {
    let mut command = Command::new(program());
    command.args(std::env::args_os().skip(1));
    command.env(feedback::VARIABLE, before.to_text());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let error = command.exec();
        eprintln!("Couldn't restart: {error}. Run the program again.");
        std::process::exit(1);
    }
    #[cfg(not(unix))]
    {
        let _ = command.spawn();
        std::process::exit(0);
    }
}
