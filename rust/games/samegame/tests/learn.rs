//! Learning mode tells what the last save changed, and offers lessons.

use egui_kittest::Harness;
use kit::egui;
use egui_kittest::kittest::Queryable;
use kit::feedback::Feedback;
use kit::learn::LearnApp;
use samegame::{Rules, SOLUTION};

/// Step 1 doesn't work: every tile is red.
const STEP_ONE_FAILS: Rules = Rules { random_color: |_, _| 0, ..SOLUTION };
/// Step 1 works, and step 2 doesn't.
const STEP_TWO_FAILS: Rules = Rules { tile_at: |_, _| None, ..SOLUTION };

/// Moves the mouse onto the button called label, then clicks it.
fn click(harness: &mut Harness<'static, LearnApp<Rules>>, label: &str) {
    harness.get_by_label(label).hover();
    harness.run_steps(2);
    harness.get_by_label(label).click();
    harness.run_steps(3);
}

fn harness(rules: Rules, feedback: Option<Feedback>) -> Harness<'static, LearnApp<Rules>> {
    kit::storage::use_memory();
    Harness::builder()
        // Taller than a real window, so that clicks reach the bottom of the guide.
        .with_size(egui::vec2(1440.0, 1300.0))
        .with_step_dt(1.0 / 60.0)
        .build_eframe(move |cc| LearnApp::measured(&cc.egui_ctx, samegame::learning(rules)).with_feedback(feedback))
}

#[test]
fn says_nothing_extra_without_a_save() {
    let mut harness = harness(STEP_ONE_FAILS, None);
    harness.run_steps(10);
    harness.get_by_label("Step 1: random_color");
    harness.get_by_label("Checked your code just now");
    assert!(harness.query_by_label("Close").is_none(), "no toast");
}

#[test]
fn a_step_that_passed_gets_a_toast_and_a_card() {
    let mut harness = harness(STEP_TWO_FAILS, Some(Feedback::Passed { from: 0, to: 1 }));
    harness.run_steps(30);
    assert_eq!(harness.get_all_by_label("Step 1 passed!").count(), 2, "the toast and the card");
    harness.get_by_label("Then go on with step 2 below.");
    harness.get_by_label("Step 2: tile_at");
    // The toast goes away by itself.
    harness.run_steps(9 * 60);
    assert_eq!(harness.get_all_by_label("Step 1 passed!").count(), 1);
}

#[test]
fn the_toast_can_be_closed() {
    let mut harness = harness(STEP_TWO_FAILS, Some(Feedback::Passed { from: 0, to: 1 }));
    harness.run_steps(30);
    click(&mut harness, "Close");
    assert_eq!(harness.get_all_by_label("Step 1 passed!").count(), 1);
}

#[test]
fn the_whole_game() {
    let mut harness = harness(SOLUTION, Some(Feedback::Passed { from: 12, to: 13 }));
    harness.run_steps(30);
    assert_eq!(harness.get_all_by_label("You built the whole game!").count(), 2);
    harness.get_by_label("You built it!");
}

#[test]
fn a_step_that_stopped_passing() {
    let mut harness = harness(STEP_ONE_FAILS, Some(Feedback::Broke { from: 1, to: 0 }));
    harness.run_steps(30);
    harness.get_by_label("Step 1 stopped passing");
    harness.get_by_label_contains("Step 1 stopped passing. It passed before your last save.");
}

#[test]
fn closer_further_and_the_same() {
    let cases = [
        (Feedback::Closer { before: 0, passed: 1 }, "Closer: 1 of 4 checks pass", "Closer! 1 of 4 checks pass now, up from 0."),
        (Feedback::Further { before: 3, passed: 1 }, "1 of 4 checks pass now", "1 of 4 checks pass now, down from 3."),
        (Feedback::Same { passed: 1, changed: true }, "Checked: 1 of 4 checks pass", "Checked your new code."),
        (Feedback::Same { passed: 1, changed: false }, "Checked: 1 of 4 checks pass", "Checked again: the same results as before."),
    ];
    for (feedback, toast, note) in cases {
        let mut harness = harness(STEP_ONE_FAILS, Some(feedback));
        harness.run_steps(30);
        harness.get_by_label(toast);
        harness.get_by_label_contains(note);
        harness.get_by_label("1 of 4 pass. The step is done when they all do.");
    }
}

#[test]
fn a_lesson_chip_opens_its_quiz_over_the_game() {
    let mut harness = harness(STEP_ONE_FAILS, Some(Feedback::Same { passed: 1, changed: false }));
    harness.run_steps(10);
    click(&mut harness, "Random numbers");
    assert_eq!(harness.state_mut().quizzes().lesson(), Some("random"));
    harness.get_by_label("Random numbers: from 0 up to 1");
    assert!(harness.query_by_label("Checked: 1 of 4 checks pass").is_none(), "no toast over the quiz");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);
    assert!(!harness.state_mut().quizzes().is_open());
    click(&mut harness, "Quizzes on the basics");
    assert!(harness.state_mut().quizzes().is_open());
}
