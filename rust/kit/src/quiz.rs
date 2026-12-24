//! The window with the lessons and their quizzes, over everything else.
//! The guide opens it from a step's lesson chips and from the link at its
//! bottom, and the game list from its button. Esc, the close button or a
//! click beside it closes it.

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    self, Align, Color32, CursorIcon, Frame, Id, Label, Layout, Margin, Modal, Response, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, Ui, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::lessons::{self, PANICS, Question};
use crate::{theme, ui};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Closed,
    All,
    Lesson(usize),
}

enum Action {
    Close,
    All,
    Open(usize),
}

pub struct Quizzes {
    view: View,
    /// For each question of the open lesson, the choices picked so far. 0 is the right one.
    picked: Vec<Vec<usize>>,
    /// What the open lesson's example gives.
    example: String,
    /// Which lessons are done, by their place in lessons::all().
    done: Vec<bool>,
    to_top: bool,
}

impl Default for Quizzes {
    fn default() -> Self {
        Quizzes {
            view: View::Closed,
            picked: Vec::new(),
            example: String::new(),
            done: lessons::all().iter().map(|lesson| lessons::is_done(lesson.id)).collect(),
            to_top: false,
        }
    }
}

impl Quizzes {
    /// Opens the list of all lessons.
    pub fn open_all(&mut self) {
        self.view = View::All;
        self.to_top = true;
    }

    /// Opens a lesson, with its quiz not answered yet.
    pub fn open(&mut self, id: &str) {
        if let Some(index) = lessons::all().iter().position(|lesson| lesson.id == id) {
            self.open_at(index);
        }
    }

    fn open_at(&mut self, index: usize) {
        let lesson = &lessons::all()[index];
        self.view = View::Lesson(index);
        self.picked = vec![Vec::new(); lesson.questions.len()];
        self.example = lessons::outcome(&lesson.example);
        self.to_top = true;
    }

    pub fn close(&mut self) {
        self.view = View::Closed;
    }

    pub fn is_open(&self) -> bool {
        self.view != View::Closed
    }

    /// The id of the lesson on show, if one is.
    pub fn lesson(&self) -> Option<&'static str> {
        match self.view {
            View::Lesson(index) => Some(lessons::all()[index].id),
            _ => None,
        }
    }

    pub fn is_done(&self, id: &str) -> bool {
        lessons::all().iter().zip(&self.done).any(|(lesson, &done)| done && lesson.id == id)
    }

    /// Draws the window, if it's open.
    pub fn show(&mut self, ctx: &egui::Context) {
        if self.view == View::Closed {
            return;
        }
        let screen = ctx.content_rect();
        let width = (screen.width() - 24.0).min(736.0);
        let height = (screen.height() - 24.0).max(240.0);
        let frame = Frame::new()
            .fill(theme::CONTROL)
            .corner_radius(16)
            .inner_margin(Margin { left: 24, right: 8, top: 12, bottom: 12 })
            .shadow(egui::Shadow { offset: [0, 20], blur: 60, spread: 0, color: Color32::from_black_alpha(110) });
        let mut action = None;
        let modal = Modal::new(Id::new("quizzes")).backdrop_color(theme::BACKDROP).frame(frame).show(ctx, |ui| {
            ui.set_width(width - 32.0);
            let mut scroll = ScrollArea::vertical().max_height(height - 24.0).min_scrolled_height(height - 24.0).auto_shrink([false, true]);
            if std::mem::take(&mut self.to_top) {
                scroll = scroll.vertical_scroll_offset(0.0);
            }
            scroll.show(ui, |ui| {
                Frame::new().inner_margin(Margin { left: 0, right: 16, top: 0, bottom: 12 }).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 8.0;
                    action = match self.view {
                        View::All => self.all_ui(ui),
                        View::Lesson(index) => self.lesson_ui(ui, index),
                        View::Closed => None,
                    };
                });
            });
        });
        if modal.should_close() {
            action = Some(Action::Close);
        }
        match action {
            Some(Action::Close) => self.close(),
            Some(Action::All) => self.open_all(),
            Some(Action::Open(index)) => self.open_at(index),
            None => {}
        }
    }

    fn all_ui(&mut self, ui: &mut Ui) -> Option<Action> {
        let mut action = top_bar(ui, false);
        label(ui, "Quizzes on the basics", ui::bold(28.0), theme::TEXT);
        ui::rich_label(
            ui,
            "Short lessons on the parts of Rust that the steps use, each with a quiz. They are all optional: take any of them, in any order, whenever you like.",
            16.0,
            theme::TEXT,
        );
        let done = self.done.iter().filter(|&&done| done).count();
        label(ui, format!("{done} of {} done", self.done.len()), ui::regular(15.0), theme::MUTED);

        let all = lessons::all();
        let mut groups: Vec<&str> = Vec::new();
        for lesson in all {
            if !groups.contains(&lesson.group) {
                groups.push(lesson.group);
            }
        }
        let gap = 8.0;
        let card_width = ((ui.available_width() - gap) / 2.0).floor();
        for group in groups {
            ui.add_space(10.0);
            label(ui, group, ui::bold(18.0), theme::TEXT);
            let members: Vec<usize> = (0..all.len()).filter(|&index| all[index].group == group).collect();
            for pair in members.chunks(2) {
                let galleys: Vec<_> = pair
                    .iter()
                    .map(|&index| {
                        let room = card_width - 28.0 - if self.done[index] { 80.0 } else { 0.0 };
                        ui.painter().layout(all[index].title.to_owned(), ui::bold(15.0), theme::TEXT, room)
                    })
                    .collect();
                let height = galleys.iter().map(|galley| galley.size().y).fold(0.0, f32::max).max(20.0) + 26.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (&index, galley) in pair.iter().zip(galleys) {
                        if lesson_card(ui, galley, all[index].title, self.done[index], vec2(card_width, height)).clicked() {
                            action = Some(Action::Open(index));
                        }
                    }
                });
            }
        }
        action
    }

    fn lesson_ui(&mut self, ui: &mut Ui, index: usize) -> Option<Action> {
        let lesson = &lessons::all()[index];
        let mut action = top_bar(ui, true);
        label(ui, lesson.group.to_uppercase(), ui::bold(13.0), theme::MUTED);
        ui.horizontal_wrapped(|ui| {
            label(ui, lesson.title, ui::bold(26.0), theme::TEXT);
            if self.done[index] {
                done_badge(ui);
            }
        });
        let before: Vec<usize> = lesson.before.iter().filter_map(|id| lessons::all().iter().position(|each| each.id == *id)).collect();
        if !before.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                label(ui, "It helps to know ", ui::regular(16.0), theme::TEXT);
                for (count, &other) in before.iter().enumerate() {
                    if count > 0 {
                        label(ui, " and ", ui::regular(16.0), theme::TEXT);
                    }
                    if link(ui, lessons::all()[other].label, 16.0).clicked() {
                        action = Some(Action::Open(other));
                    }
                }
                label(ui, " first.", ui::regular(16.0), theme::TEXT);
            });
        }
        for paragraph in lesson.explain {
            ui::rich_label(ui, paragraph, 16.0, theme::TEXT);
        }

        ui.add_space(10.0);
        label(ui, "Example", ui::bold(19.0), theme::TEXT);
        code_block(ui, lesson.example.text);
        Frame::new().stroke(Stroke::new(2.0, theme::CONTROL_EDGE)).corner_radius(10).inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.add_sized(vec2(64.0, 20.0), Label::new(RichText::new("gives").font(ui::regular(13.0)).color(theme::MUTED)));
                ui.add(Label::new(value_text(&self.example, f32::INFINITY)).wrap());
            });
        });

        ui.add_space(10.0);
        label(ui, "Quiz", ui::bold(19.0), theme::TEXT);
        label(ui, "Pick an answer. Not sure? Guess, or have another look at the example.", ui::regular(15.0), theme::MUTED);
        for (number, question) in lesson.questions.iter().enumerate() {
            ui.add_space(8.0);
            self.question_ui(ui, number, question);
        }

        let right = self.picked.iter().filter(|picked| picked.contains(&0)).count();
        let all_right = right == lesson.questions.len();
        if all_right && !self.done[index] {
            lessons::mark_done(lesson.id);
            self.done[index] = true;
        }
        ui.add_space(10.0);
        let score = if all_right {
            "All right! You know this one now.".to_owned()
        } else {
            format!("{right} of {} answered", lesson.questions.len())
        };
        label(ui, score, ui::bold(16.0), if all_right { theme::GOOD_TEXT } else { theme::TEXT });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui::button(ui, "Close", ui::Look::Primary, true).clicked() {
                action = Some(Action::Close);
            }
            if ui::button(ui, "More quizzes", ui::Look::Plain, true).clicked() {
                action = Some(Action::All);
            }
        });
        action
    }

    fn question_ui(&mut self, ui: &mut Ui, number: usize, question: &Question) {
        let picked = &mut self.picked[number];
        let is_right = picked.contains(&0);
        let mut chosen = None;
        match question {
            Question::Code { code, choices, why } => {
                label(ui, format!("{}. What does this give?", number + 1), ui::bold(16.0), theme::TEXT);
                indented(ui, |ui| {
                    code_block(ui, code.text);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        for choice in lessons::mixed_up(choices.len(), &choices.join("\n")) {
                            let state = state_of(picked, choice);
                            if choice_button(ui, choices[choice], false, state, !is_right && state == State::Open).clicked() {
                                chosen = Some(choice);
                            }
                        }
                    });
                    answer_note(ui, is_right, !picked.is_empty(), why);
                });
            }
            Question::Pick { target, choices, why } => {
                ui::rich_label(ui, &format!("**{}. Which one gives** `{target}`**?**", number + 1), 16.0, theme::TEXT);
                indented(ui, |ui| {
                    let texts: Vec<&str> = choices.iter().map(|code| code.text).collect();
                    for choice in lessons::mixed_up(choices.len(), &texts.join("\n")) {
                        let state = state_of(picked, choice);
                        if choice_button(ui, texts[choice], true, state, !is_right && state == State::Open).clicked() {
                            chosen = Some(choice);
                        }
                    }
                    answer_note(ui, is_right, !picked.is_empty(), why);
                });
            }
        }
        if let Some(choice) = chosen {
            picked.push(choice);
        }
    }
}

fn label(ui: &mut Ui, text: impl Into<String>, font: egui::FontId, color: Color32) -> Response {
    ui.add(Label::new(RichText::new(text.into()).font(font).color(color)).wrap())
}

/// Text that looks like a link and acts like a button.
fn link(ui: &mut Ui, text: &str, size: f32) -> Response {
    let response = ui.add(Label::new(RichText::new(text).font(ui::bold(size)).color(theme::ACCENT).underline()).sense(Sense::click()));
    response.on_hover_cursor(CursorIcon::PointingHand)
}

fn indented(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) {
    ui.horizontal_top(|ui| {
        ui.add_space(20.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            contents(ui);
        });
    });
}

/// "‹ All quizzes" on the left when back is true, and the close button on the right.
fn top_bar(ui: &mut Ui, back: bool) -> Option<Action> {
    let mut action = None;
    ui.horizontal(|ui| {
        ui.set_min_height(36.0);
        if back && link(ui, "‹ All quizzes", 15.0).clicked() {
            action = Some(Action::All);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (rect, response) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
            if response.hovered() {
                ui.painter().rect_filled(rect, 8.0, theme::PAGE);
            }
            ui::cross_mark(ui.painter(), rect.center(), 22.0, theme::TEXT, 2.0);
            response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Close"));
            if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                action = Some(Action::Close);
            }
        });
    });
    action
}

fn code_block(ui: &mut Ui, code: &str) {
    Frame::new().fill(theme::PAGE).corner_radius(10).inner_margin(Margin::symmetric(16, 12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(Label::new(RichText::new(code).font(ui::mono(15.0)).color(theme::TEXT)).wrap());
    });
}

/// A value as {:?} writes it, in code, or "it panics" in italics.
fn value_text(value: &str, width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let format = if value == PANICS {
        TextFormat { font_id: ui::regular(15.0), color: theme::TEXT, italics: true, ..TextFormat::default() }
    } else {
        TextFormat { font_id: ui::mono(15.0), color: theme::TEXT, ..TextFormat::default() }
    };
    job.append(value, 0.0, format);
    job.wrap.max_width = width;
    job
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Open,
    Right,
    Wrong,
}

fn state_of(picked: &[usize], choice: usize) -> State {
    match (picked.contains(&choice), choice == 0) {
        (false, _) => State::Open,
        (true, true) => State::Right,
        (true, false) => State::Wrong,
    }
}

/// One answer to pick: a value side by side with the others, or a piece of
/// code across the whole width. Picked, it turns green with ✓ or red with ✗.
fn choice_button(ui: &mut Ui, text: &str, full_width: bool, state: State, enabled: bool) -> Response {
    let padding = vec2(14.0, 10.0);
    let mark = if state == State::Open { 0.0 } else { 22.0 };
    let room = ui.available_width() - 2.0 * padding.x - mark;
    let galley = ui.painter().layout_job(value_text(text, room));
    let width = if full_width { ui.available_width() } else { (galley.size().x + 2.0 * padding.x + mark).max(150.0).min(ui.available_width()) };
    let size = vec2(width, (galley.size().y + 2.0 * padding.y).max(44.0));
    let (rect, response) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let (fill, stroke) = match state {
        State::Open if enabled && response.hovered() => (theme::CONTROL, Stroke::new(1.0, theme::ACCENT)),
        State::Open => (theme::CONTROL, Stroke::new(1.0, theme::CONTROL_EDGE)),
        State::Right => (theme::GOOD_BACK, Stroke::new(2.0, theme::GOOD)),
        State::Wrong => (theme::BAD_BACK, Stroke::new(2.0, theme::BAD)),
    };
    let painter = ui.painter();
    painter.rect(rect, 10.0, fill, stroke, StrokeKind::Inside);
    let left = rect.left() + padding.x;
    match state {
        State::Right => ui::check_mark(painter, pos2(left + 7.0, rect.center().y), 14.0, theme::GOOD_TEXT, 2.5),
        State::Wrong => ui::cross_mark(painter, pos2(left + 7.0, rect.center().y), 14.0, theme::BAD_TEXT, 2.5),
        State::Open => {}
    }
    let top = rect.center().y - galley.size().y / 2.0;
    painter.galley(pos2(left + mark, top), galley, theme::TEXT);
    let answer = match state {
        State::Open => text.to_owned(),
        State::Right => format!("{text}, right"),
        State::Wrong => format!("{text}, wrong"),
    };
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, &answer));
    if enabled { response.on_hover_cursor(CursorIcon::PointingHand) } else { response }
}

fn answer_note(ui: &mut Ui, is_right: bool, picked_any: bool, why: &str) {
    let (fill, color, text) = if is_right {
        (theme::GOOD_BACK, theme::GOOD_TEXT, format!("**Right!** {why}"))
    } else if picked_any {
        (theme::BAD_BACK, theme::BAD_TEXT, "**Not quite.** Try another answer, or read the explanation above again.".to_owned())
    } else {
        return;
    };
    Frame::new().fill(fill).corner_radius(8).inner_margin(Margin::symmetric(12, 6)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui::rich_label(ui, &text, 15.0, color);
    });
}

/// A green "✓ Done".
fn done_badge(ui: &mut Ui) {
    let galley = ui.painter().layout_no_wrap("Done".to_owned(), ui::bold(13.0), theme::GOOD_TEXT);
    let size = vec2(galley.size().x + 36.0, 24.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let rect = egui::Rect::from_center_size(pos2(rect.center().x, rect.center().y), size);
    let painter = ui.painter();
    painter.rect_filled(rect, 12.0, theme::GOOD_BACK);
    ui::check_mark(painter, pos2(rect.left() + 15.0, rect.center().y), 11.0, theme::GOOD_TEXT, 2.0);
    painter.galley(pos2(rect.left() + 25.0, rect.center().y - galley.size().y / 2.0), galley, theme::GOOD_TEXT);
}

fn lesson_card(ui: &mut Ui, galley: std::sync::Arc<egui::Galley>, title: &str, done: bool, size: egui::Vec2) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let edge = if response.hovered() { theme::ACCENT } else { theme::CONTROL_EDGE };
    let painter = ui.painter();
    painter.rect(rect, 10.0, theme::CONTROL, Stroke::new(1.0, edge), StrokeKind::Inside);
    painter.galley(pos2(rect.left() + 14.0, rect.center().y - galley.size().y / 2.0), galley, theme::TEXT);
    if done {
        let badge = egui::Rect::from_min_size(pos2(rect.right() - 82.0, rect.center().y - 12.0), vec2(70.0, 24.0));
        painter.rect_filled(badge, 12.0, theme::GOOD_BACK);
        ui::check_mark(painter, pos2(badge.left() + 15.0, badge.center().y), 11.0, theme::GOOD_TEXT, 2.0);
        painter.text(pos2(badge.left() + 25.0, badge.center().y), egui::Align2::LEFT_CENTER, "Done", ui::bold(13.0), theme::GOOD_TEXT);
    }
    let name = if done { format!("{title}, done") } else { title.to_owned() };
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &name));
    response.on_hover_cursor(CursorIcon::PointingHand)
}
