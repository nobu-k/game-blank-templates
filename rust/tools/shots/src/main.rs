//! Pictures of the games without a screen, to check how they look and play.
//! Nothing opens on the desktop: frames are drawn in memory and saved as PNGs.
//! Scores and finished quizzes stay in memory too, so they start empty.
//!
//!     cargo run -p shots -- home OUT.png
//!     cargo run -p shots -- play GAME OUT.png [ACTION...]
//!     cargo run -p shots -- learn GAME OUT.png [ACTION...]     (on the learner's code)
//!     cargo run -p shots -- solved GAME OUT.png [ACTION...]    (learning mode, every step done)
//!     cargo run -p shots -- learn-real GAME OUT.png [ACTION...]
//!         (checks run by the learner's program, as in real learning mode: build it first)
//!     cargo run -p shots -- learn-watch GAME OUT.png [ACTION...]
//!         (also rebuilds and restarts when a step file is saved)
//!
//! Actions run in order, and OUT.png is taken at the end:
//!
//!     hover:X,Y   click:X,Y   rclick:X,Y (right button)
//!     press:X,Y   release:X,Y (a drag: press, hover along the way, release)
//!     key:NAME (egui's key names: key:ArrowLeft, key:U, key:8, key:Space;
//!         with modifiers: key:Ctrl+Z, key:Shift+Tab)
//!     frames:N    shot:FILE.png (an extra picture along the way)
//!     wait:SECONDS (real time, for rebuilds)    run:SHELL-COMMAND
//!     label:TEXT (clicks the button or link called TEXT, such as label:Map)
//!     scroll:X,Y,DY (the mouse wheel at X,Y: a positive DY scrolls down)
//!     lesson:ID (opens a lesson's quiz)    quizzes (opens the list of all lessons)
//!
//! In learning mode, KIT_RESULTS_BEFORE=... gives the results from before a
//! save, to show what it changed: the toast, the card or the note. Each run
//! prints the results it measured, in that form.

use eframe::egui::{self, Event, Key, Modifiers, PointerButton, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::feedback::{self, Snapshot};
use kit::learn::LearnApp;
use kit::quiz::Quizzes;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Learn,
    Solved,
    Real,
    Watch,
}

/// Something that can show the quiz window.
trait App: eframe::App {
    fn quizzes(&mut self) -> &mut Quizzes;
}

impl<R: Copy + 'static> App for LearnApp<R> {
    fn quizzes(&mut self) -> &mut Quizzes {
        LearnApp::quizzes(self)
    }
}

impl App for kit::PlayApp {
    fn quizzes(&mut self) -> &mut Quizzes {
        kit::PlayApp::quizzes(self)
    }
}

fn open<R: Copy + 'static>(ctx: &egui::Context, setup: kit::learn::Setup<R>, mode: Mode) -> Box<dyn App> {
    let app = if mode == Mode::Learn || mode == Mode::Solved {
        LearnApp::measured(ctx, setup)
    } else {
        // The learner's program sits next to this one.
        let program = std::env::current_exe().unwrap().with_file_name(setup.package);
        let progress = kit::learn::measure_in_child(&setup, &program);
        LearnApp::new(ctx, setup, progress, mode == Mode::Watch)
    };
    println!("results: {}={}", feedback::VARIABLE, Snapshot::of(app.progress()).to_text());
    let feedback = feedback::since_restart(app.progress());
    Box::new(app.with_feedback(feedback))
}

fn learning(game: &str, mode: Mode, ctx: &egui::Context) -> Box<dyn App> {
    match game {
        "samegame" => open(ctx, samegame::learning(if mode == Mode::Solved { samegame::SOLUTION } else { samegame_learn::RULES }), mode),
        "lightsout" => open(ctx, lightsout::learning(if mode == Mode::Solved { lightsout::SOLUTION } else { lightsout_learn::RULES }), mode),
        "fifteen" => open(ctx, fifteen::learning(if mode == Mode::Solved { fifteen::SOLUTION } else { fifteen_learn::RULES }), mode),
        "tictactoe" => open(ctx, tictactoe::learning(if mode == Mode::Solved { tictactoe::SOLUTION } else { tictactoe_learn::RULES }), mode),
        "snake" => open(ctx, snake::learning(if mode == Mode::Solved { snake::SOLUTION } else { snake_learn::RULES }), mode),
        "minesweeper" => open(ctx, minesweeper::learning(if mode == Mode::Solved { minesweeper::SOLUTION } else { minesweeper_learn::RULES }), mode),
        "memory" => open(ctx, memory::learning(if mode == Mode::Solved { memory::SOLUTION } else { memory_learn::RULES }), mode),
        "codebreaker" => open(ctx, codebreaker::learning(if mode == Mode::Solved { codebreaker::SOLUTION } else { codebreaker_learn::RULES }), mode),
        "bricks" => open(ctx, bricks::learning(if mode == Mode::Solved { bricks::SOLUTION } else { bricks_learn::RULES }), mode),
        "echo" => open(ctx, echo::learning(if mode == Mode::Solved { echo::SOLUTION } else { echo_learn::RULES }), mode),
        "fourinarow" => open(ctx, fourinarow::learning(if mode == Mode::Solved { fourinarow::SOLUTION } else { fourinarow_learn::RULES }), mode),
        "sudoku" => open(ctx, sudoku::learning(if mode == Mode::Solved { sudoku::SOLUTION } else { sudoku_learn::RULES }), mode),
        "blocks" => open(ctx, blocks::learning(if mode == Mode::Solved { blocks::SOLUTION } else { blocks_learn::RULES }), mode),
        "reversi" => open(ctx, reversi::learning(if mode == Mode::Solved { reversi::SOLUTION } else { reversi_learn::RULES }), mode),
        "dotsandboxes" => open(ctx, dotsandboxes::learning(if mode == Mode::Solved { dotsandboxes::SOLUTION } else { dotsandboxes_learn::RULES }), mode),
        "doubles" => open(ctx, doubles::learning(if mode == Mode::Solved { doubles::SOLUTION } else { doubles_learn::RULES }), mode),
        "wordguess" => open(ctx, wordguess::learning(if mode == Mode::Solved { wordguess::SOLUTION } else { wordguess_learn::RULES }), mode),
        "pegsolitaire" => open(ctx, pegsolitaire::learning(if mode == Mode::Solved { pegsolitaire::SOLUTION } else { pegsolitaire_learn::RULES }), mode),
        "flood" => open(ctx, flood::learning(if mode == Mode::Solved { flood::SOLUTION } else { flood_learn::RULES }), mode),
        "seabattle" => open(ctx, seabattle::learning(if mode == Mode::Solved { seabattle::SOLUTION } else { seabattle_learn::RULES }), mode),
        "mancala" => open(ctx, mancala::learning(if mode == Mode::Solved { mancala::SOLUTION } else { mancala_learn::RULES }), mode),
        "twentyone" => open(ctx, twentyone::learning(if mode == Mode::Solved { twentyone::SOLUTION } else { twentyone_learn::RULES }), mode),
        "nonogram" => open(ctx, nonogram::learning(if mode == Mode::Solved { nonogram::SOLUTION } else { nonogram_learn::RULES }), mode),
        "towers" => open(ctx, towers::learning(if mode == Mode::Solved { towers::SOLUTION } else { towers_learn::RULES }), mode),
        "fivedice" => open(ctx, fivedice::learning(if mode == Mode::Solved { fivedice::SOLUTION } else { fivedice_learn::RULES }), mode),
        "maze" => open(ctx, maze::learning(if mode == Mode::Solved { maze::SOLUTION } else { maze_learn::RULES }), mode),
        "checkers" => open(ctx, checkers::learning(if mode == Mode::Solved { checkers::SOLUTION } else { checkers_learn::RULES }), mode),
        other => panic!("no learning mode for {other}: add it to tools/shots/src/main.rs"),
    }
}

struct Wrapped(Box<dyn App>);

impl eframe::App for Wrapped {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.0.update(ctx, frame);
    }
}

fn save(harness: &mut Harness<'_, Wrapped>, path: &str) {
    harness.run_steps(2);
    let image = harness.render().expect("couldn't draw the frame");
    image.save(path).expect("couldn't save the picture");
    println!("saved {path}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (command, rest) = args.split_first().expect("usage: shots home|play|learn|solved ...");
    let (game, out, actions) = match command.as_str() {
        "home" => (String::new(), rest[0].clone(), &rest[1..]),
        _ => (rest[0].clone(), rest[1].clone(), &rest[2..]),
    };
    println!("shots started, process {}", std::process::id());
    kit::storage::use_memory();
    let size = if command.starts_with("learn") || command == "solved" { vec2(1440.0, 860.0) } else { vec2(1040.0, 780.0) };
    let mut harness = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).build_eframe(|cc| {
        let ctx = cc.egui_ctx.clone();
        match command.as_str() {
            "home" => Wrapped(Box::new(kit::PlayApp::new(&ctx, classic_games::games(), None))),
            "play" => Wrapped(Box::new(kit::PlayApp::new(&ctx, classic_games::games(), Some(&game)))),
            "learn" => Wrapped(learning(&game, Mode::Learn, &ctx)),
            "solved" => Wrapped(learning(&game, Mode::Solved, &ctx)),
            "learn-real" => Wrapped(learning(&game, Mode::Real, &ctx)),
            "learn-watch" => Wrapped(learning(&game, Mode::Watch, &ctx)),
            other => panic!("unknown command {other}"),
        }
    });
    harness.run_steps(30);
    for action in actions {
        let (kind, value) = action.split_once(':').unwrap_or((action, ""));
        let point = || {
            let (x, y) = value.split_once(',').expect("X,Y");
            pos2(x.parse().unwrap(), y.parse().unwrap())
        };
        match kind {
            "hover" => {
                harness.hover_at(point());
                harness.run_steps(2);
            }
            "click" | "rclick" => {
                let pos = point();
                let button = if kind == "click" { PointerButton::Primary } else { PointerButton::Secondary };
                harness.hover_at(pos);
                harness.run_steps(1);
                for pressed in [true, false] {
                    harness.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
                    harness.run_steps(1);
                }
            }
            "press" | "release" => {
                let pos = point();
                harness.hover_at(pos);
                harness.run_steps(1);
                let pressed = kind == "press";
                harness.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
                harness.run_steps(2);
            }
            "key" => {
                let mut modifiers = Modifiers::NONE;
                let mut name = value;
                while let Some((modifier, rest)) = name.split_once('+').filter(|(_, rest)| !rest.is_empty()) {
                    match modifier {
                        "Ctrl" => modifiers.ctrl = true,
                        "Shift" => modifiers.shift = true,
                        "Alt" => modifiers.alt = true,
                        other => panic!("unknown modifier {other}"),
                    }
                    name = rest;
                }
                modifiers.command = modifiers.ctrl;
                let key = Key::from_name(name).unwrap_or_else(|| panic!("unknown key {name}"));
                harness.key_press_modifiers(modifiers, key);
                harness.run_steps(2);
            }
            "frames" => harness.run_steps(value.parse().unwrap()),
            "wait" => {
                let until = std::time::Instant::now() + std::time::Duration::from_secs_f32(value.parse().unwrap());
                while std::time::Instant::now() < until {
                    harness.run_steps(1);
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
            }
            "run" => {
                let status = std::process::Command::new("sh").arg("-c").arg(value).status().expect("couldn't run sh");
                println!("ran {value}: {status}");
            }
            "shot" => save(&mut harness, value),
            "scroll" => {
                let mut parts = value.split(',').map(|part| part.parse::<f32>().unwrap());
                let (x, y, dy) = (parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap());
                harness.hover_at(pos2(x, y));
                harness.run_steps(1);
                harness.event(Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -dy), modifiers: Modifiers::NONE });
                harness.run_steps(10);
            }
            "label" => {
                // egui sees a click better when the mouse was on the button a moment before.
                harness.get_by_label(value).hover();
                harness.run_steps(2);
                harness.get_by_label(value).click();
                harness.run_steps(2);
            }
            "lesson" => {
                harness.state_mut().0.quizzes().open(value);
                harness.run_steps(2);
            }
            "quizzes" => {
                harness.state_mut().0.quizzes().open_all();
                harness.run_steps(2);
            }
            other => panic!("unknown action {other}"),
        }
    }
    save(&mut harness, &out);
}
