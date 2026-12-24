//! The quiz window: every lesson shows, and answers turn right or wrong.

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::lessons::{self, Question};
use kit::quiz::Quizzes;

struct App(Quizzes);

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |_| {});
        self.0.show(ctx);
    }
}

fn harness() -> Harness<'static, App> {
    kit::storage::use_memory();
    // Clicks land where a button is on the screen: a tall window fits a whole lesson.
    Harness::builder().with_size(egui::vec2(1040.0, 3200.0)).with_step_dt(1.0 / 60.0).build_eframe(|cc| {
        kit::ui::setup(&cc.egui_ctx);
        App(Quizzes::default())
    })
}

/// Moves the mouse onto the button called label, then clicks it.
fn click(harness: &mut Harness<'static, App>, label: &str) {
    harness.get_by_label(label).hover();
    harness.run_steps(2);
    harness.get_by_label(label).click();
    harness.run_steps(3);
}

/// The right answer and a wrong one to the first question of a lesson, as the buttons call them.
fn first_answers(id: &str) -> (String, String) {
    match &lessons::find(id).unwrap().questions[0] {
        Question::Code { choices, .. } => (choices[0].to_owned(), choices[1].to_owned()),
        Question::Pick { choices, .. } => (choices[0].text.to_owned(), choices[1].text.to_owned()),
    }
}

#[test]
fn shows_every_lesson_and_the_list() {
    let mut harness = harness();
    for lesson in lessons::all() {
        harness.state_mut().0.open(lesson.id);
        harness.run_steps(3);
        assert_eq!(harness.state().0.lesson(), Some(lesson.id));
        harness.get_by_label(lesson.title);
        harness.get_by_label("1. What does this give?");
    }
    harness.state_mut().0.open_all();
    harness.run_steps(3);
    harness.get_by_label("Quizzes on the basics");
    harness.get_by_label(&format!("0 of {} done", lessons::all().len()));
    click(&mut harness, lessons::all()[0].title);
    assert_eq!(harness.state().0.lesson(), Some(lessons::all()[0].id), "a card opens its lesson");
}

#[test]
fn a_wrong_answer_turns_red_and_the_right_one_green() {
    let mut harness = harness();
    harness.state_mut().0.open("map");
    harness.run_steps(3);
    let (right, wrong) = first_answers("map");
    click(&mut harness, &wrong);
    harness.get_by_label(&format!("{wrong}, wrong"));
    harness.get_by_label_contains("Not quite.");
    click(&mut harness, &right);
    harness.get_by_label(&format!("{right}, right"));
    harness.get_by_label_contains("Right!");
    let count = lessons::find("map").unwrap().questions.len();
    harness.get_by_label(&format!("1 of {count} answered"));
    assert!(!lessons::is_done("map"));
}

#[test]
fn answering_every_question_finishes_the_lesson() {
    let mut harness = harness();
    harness.state_mut().0.open("closures");
    harness.run_steps(3);
    for question in &lessons::find("closures").unwrap().questions {
        let Question::Code { choices, .. } = question else { panic!("closures has only code questions") };
        click(&mut harness, choices[0]);
    }
    harness.get_by_label("All right! You know this one now.");
    assert!(lessons::is_done("closures"));
    assert!(harness.state().0.is_done("closures"));
    click(&mut harness, "More quizzes");
    harness.get_by_label(&format!("1 of {} done", lessons::all().len()));
    harness.get_by_label(&format!("{}, done", lessons::find("closures").unwrap().title));
}

#[test]
fn a_link_opens_the_lesson_to_read_first() {
    let mut harness = harness();
    harness.state_mut().0.open("map");
    harness.run_steps(3);
    click(&mut harness, "Closures");
    assert_eq!(harness.state().0.lesson(), Some("closures"));
    click(&mut harness, "‹ All quizzes");
    assert!(harness.state().0.is_open());
    assert_eq!(harness.state().0.lesson(), None);
}

#[test]
fn escape_and_the_close_button_close_it() {
    let mut harness = harness();
    harness.state_mut().0.open_all();
    harness.run_steps(3);
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);
    assert!(!harness.state().0.is_open());

    harness.state_mut().0.open_all();
    harness.run_steps(3);
    click(&mut harness, "Close");
    assert!(!harness.state().0.is_open());
}
