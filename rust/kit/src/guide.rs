//! The panel beside the game in learning mode: the step to do now, what the
//! last save changed, the lessons that help with the step, and its checks.

use std::f32::consts::{PI, TAU};
use std::ops::Range;
use std::time::{Duration, Instant};

use eframe::egui::emath::Rot2;
use eframe::egui::{
    self, Align2, Area, Color32, CursorIcon, Frame, Id, Label, LayerId, Margin, Order, Pos2, Rect, RichText, Sense, Shape, Stroke,
    StrokeKind, Ui, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::checks::{Progress, StepResult};
use crate::feedback::Feedback;
use crate::lessons::{self, Lesson};
use crate::quiz::Quizzes;
use crate::{theme, ui};

/// What learning mode is doing with the learner's code.
pub enum Status<'a> {
    Ready,
    Building,
    BuildFailed(&'a str),
}

pub struct Guide {
    /// The game's id, such as "samegame": its finished functions tell which lessons help.
    game: &'static str,
    /// What the save that started this program changed.
    feedback: Option<Feedback>,
    hint_open: bool,
    shown: Option<usize>,
    /// When the checks ran.
    checked: Instant,
    /// egui's time when the guide first showed. The animations and the toast count from it.
    started: Option<f64>,
    toast_closed: bool,
    /// The lessons for a step, found once: the step's index and its lessons.
    lessons: Option<(usize, Vec<&'static Lesson>)>,
    /// The window with the lessons.
    pub quizzes: Quizzes,
}

fn label(ui: &mut Ui, text: impl Into<String>, font: egui::FontId, color: Color32) {
    ui.add(Label::new(RichText::new(text.into()).font(font).color(color)).wrap());
}

impl Guide {
    /// game is the game's id, such as "samegame".
    pub fn new(game: &'static str) -> Guide {
        Guide {
            game,
            feedback: None,
            hint_open: false,
            shown: None,
            checked: Instant::now(),
            started: None,
            toast_closed: false,
            lessons: None,
            quizzes: Quizzes::default(),
        }
    }

    /// What the last save changed, to show in the toast and the panel.
    pub fn set_feedback(&mut self, feedback: Option<Feedback>) {
        self.feedback = feedback;
        self.toast_closed = false;
    }

    /// Seconds since the guide first showed.
    fn elapsed(&mut self, ctx: &egui::Context) -> f64 {
        let now = ctx.input(|input| input.time);
        now - *self.started.get_or_insert(now)
    }

    /// folder is where the step files are, such as "learn/samegame/src".
    pub fn ui(&mut self, ui: &mut Ui, folder: &str, progress: &Progress, status: Status) {
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            Frame::new().inner_margin(Margin::same(24)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 6.0;
                self.contents(ui, folder, progress, status);
            });
        });
        self.quizzes.show(ui.ctx());
    }

    fn contents(&mut self, ui: &mut Ui, folder: &str, progress: &Progress, status: Status) {
        match status {
            Status::Ready => {}
            Status::Building => {
                note(ui, theme::PAGE, |ui| label(ui, "Building your code…", ui::bold(16.0), theme::TEXT));
                ui.add_space(12.0);
            }
            Status::BuildFailed(errors) => {
                label(ui, "Rust can't build your code yet", ui::bold(22.0), theme::TEXT);
                ui.add_space(4.0);
                label(ui, errors, ui::mono(13.0), theme::FAIL);
                ui.add_space(4.0);
                label(ui, "Fix it and save: the game starts again by itself.", ui::regular(16.0), theme::TEXT);
                return;
            }
        }

        let elapsed = self.elapsed(ui.ctx());
        let steps = &progress.steps;
        let done = progress.finished();
        if self.shown != Some(done) {
            self.shown = Some(done);
            self.hint_open = false;
        }
        let passed = match self.feedback {
            Some(Feedback::Passed { from, to }) if from < to && to <= steps.len() => Some(from..to),
            _ => None,
        };

        squares(ui, steps.len(), done, passed.clone().unwrap_or(0..0), elapsed);
        label(ui, format!("{done} of {} steps done", steps.len()), ui::regular(14.0), theme::MUTED);
        ui.add_space(10.0);

        if let Some(passed) = passed {
            celebration(ui, steps, passed, elapsed);
            ui.add_space(16.0);
        } else {
            if let Some(feedback) = self.feedback {
                feedback_note(ui, feedback, steps, done);
                ui.add_space(12.0);
            }
            if done > 0 {
                let finished = &steps[done - 1];
                note(ui, theme::NOTE, |ui| {
                    label(ui, format!("{} works!", finished.name), ui::bold(16.0), theme::NOTE_TEXT);
                    label(ui, finished.try_it, ui::regular(16.0), theme::NOTE_TEXT);
                });
                ui.add_space(16.0);
            }
        }

        if done == steps.len() {
            label(ui, "You built it!", ui::bold(24.0), theme::TEXT);
            label(
                ui,
                "The rules of this game now run on your code. Pick another game from the list in rust/README.md.",
                ui::regular(16.0),
                theme::TEXT,
            );
        } else {
            self.step(ui, folder, &steps[done], done);
        }

        ui.add_space(24.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let link = ui.add(
                Label::new(RichText::new("Quizzes on the basics").font(ui::bold(14.0)).color(theme::ACCENT).underline()).sense(Sense::click()),
            );
            if link.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.quizzes.open_all();
            }
            label(ui, " — .map(), .filter(), loops and more", ui::regular(14.0), theme::MUTED);
        });
    }

    fn step(&mut self, ui: &mut Ui, folder: &str, current: &StepResult, index: usize) {
        label(ui, format!("Step {}: {}", index + 1, current.name), ui::bold(22.0), theme::TEXT);
        label(ui, current.goal, ui::regular(16.0), theme::TEXT);
        ui.add_space(4.0);
        label(ui, "Open this file. It explains what to do. Write the function, then save:", ui::regular(16.0), theme::TEXT);
        // A path has no spaces to wrap at: when it doesn't fit, break it after the folder.
        let path = format!("{folder}/{}", current.file);
        if ui::text_width(ui, &path, ui::mono(15.0)) <= ui.available_width() {
            label(ui, path, ui::mono(15.0), theme::TEXT);
        } else {
            label(ui, format!("{folder}/"), ui::mono(15.0), theme::TEXT);
            label(ui, current.file, ui::mono(15.0), theme::TEXT);
        }

        if self.lessons.as_ref().is_none_or(|(step, _)| *step != index) {
            self.lessons = Some((index, lessons::for_step(self.game, current.name, current.hint)));
        }
        let found = self.lessons.as_ref().map(|(_, found)| found.clone()).unwrap_or_default();
        if !found.is_empty() {
            ui.add_space(10.0);
            self.lesson_chips(ui, &found);
        }
        ui.add_space(14.0);

        label(ui, "Checks", ui::bold(17.0), theme::TEXT);
        let passed = current.checks.iter().filter(|check| check.passed()).count();
        ui::rich_label(ui, &format!("**{passed} of {}** pass. The step is done when they all do.", current.checks.len()), 15.0, theme::TEXT);
        check_bar(ui, current);
        label(ui, checked_text(self.checked.elapsed().as_secs()), ui::regular(13.0), theme::MUTED);
        ui.add_space(6.0);
        let first_failed = current.checks.iter().position(|check| !check.passed());
        for (index, result) in current.checks.iter().enumerate() {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                let (fill, mark) = if result.passed() { (theme::GOOD, ui::Mark::Check) } else { (theme::BAD, ui::Mark::Cross) };
                ui::round_mark(ui.painter(), rect.center(), 22.0, fill, mark);
                ui.vertical(|ui| {
                    ui.add_space(2.0);
                    label(ui, &result.call, ui::mono(14.0), theme::TEXT);
                });
            });
            if Some(index) == first_failed {
                ui.horizontal_top(|ui| {
                    ui.add_space(32.0);
                    note(ui, theme::PAGE, |ui| {
                        let rows = result
                            .context
                            .iter()
                            .cloned()
                            .chain([("should be".to_owned(), result.expected.clone()), ("your result".to_owned(), result.got())]);
                        for (name, value) in rows {
                            label(ui, name, ui::regular(13.0), theme::MUTED);
                            label(ui, value, ui::mono(14.0), theme::TEXT);
                            ui.add_space(4.0);
                        }
                    });
                });
            }
        }

        ui.add_space(12.0);
        let text = if self.hint_open { "Hide the hint" } else { "Show a hint" };
        let toggle = ui.add(Label::new(RichText::new(text).font(ui::bold(16.0)).color(theme::ACCENT)).sense(Sense::click()));
        if toggle.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            self.hint_open = !self.hint_open;
        }
        if self.hint_open {
            label(ui, current.hint, ui::regular(16.0), theme::TEXT);
        }
    }

    /// A dashed box with a button for each lesson that helps with the step.
    fn lesson_chips(&mut self, ui: &mut Ui, found: &[&'static Lesson]) {
        let mut opened = None;
        let response = Frame::new()
            .inner_margin(Margin { left: 14, right: 14, top: 10, bottom: 12 })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui::rich_label(ui, "**Useful here.** New to any of these? Each one has a short lesson and quiz, if you like.", 15.0, theme::TEXT);
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    for lesson in found {
                        if chip(ui, lesson, self.quizzes.is_done(lesson.id)).clicked() {
                            opened = Some(lesson.id);
                        }
                    }
                });
            })
            .response;
        ui::dashed_rect(ui.painter(), response.rect, 10.0, Stroke::new(1.0, theme::CONTROL_EDGE), 5.0, 4.0);
        if let Some(id) = opened {
            self.quizzes.open(id);
        }
    }

    /// A short message over the game, over, so that it can't be missed. It goes
    /// away by itself after a few seconds, or when closed.
    pub fn toast(&mut self, ctx: &egui::Context, over: Rect, progress: &Progress) {
        let Some(feedback) = self.feedback else { return };
        if self.toast_closed || self.quizzes.is_open() {
            return;
        }
        let elapsed = self.elapsed(ctx);
        let lasts = if matches!(feedback, Feedback::Passed { .. }) { 8.0 } else { 5.0 };
        if elapsed >= lasts {
            return;
        }
        let appear = (elapsed / 0.35) as f32;
        ctx.request_repaint_after(if appear < 1.0 { Duration::ZERO } else { Duration::from_secs_f64(lasts - elapsed) });
        let checks = progress.steps.get(progress.finished()).map_or(0, |step| step.checks.len());
        let (tone, text) = toast_text(feedback, progress.steps.len(), checks);
        let (fill, color, mark_fill, stroke, mark) = match tone {
            Tone::Good => (theme::GOOD_BACK, theme::GOOD_TEXT, theme::GOOD, Stroke::new(2.0, theme::GOOD), ui::Mark::Check),
            Tone::Warn => (theme::WARN_BACK, theme::WARN_TEXT, theme::WARN_TEXT, Stroke::NONE, ui::Mark::Warning),
            Tone::Bad => (theme::BAD_BACK, theme::BAD_TEXT, theme::BAD, Stroke::NONE, ui::Mark::Warning),
            Tone::Neutral => (theme::CONTROL, theme::TEXT, theme::MUTED, Stroke::NONE, ui::Mark::Again),
        };
        let slide = theme::ease_out_cubic(appear);
        let top = over.top() + 10.0 - 24.0 * (1.0 - slide);
        Area::new(Id::new("learn-toast")).order(Order::Foreground).pivot(Align2::CENTER_TOP).fixed_pos(pos2(over.center().x, top)).show(
            ctx,
            |ui| {
                ui.multiply_opacity(slide);
                Frame::new()
                    .fill(fill)
                    .stroke(stroke)
                    .corner_radius(24)
                    .inner_margin(Margin { left: 8, right: 8, top: 8, bottom: 8 })
                    .shadow(egui::Shadow { offset: [0, 10], blur: 30, spread: 0, color: Color32::from_black_alpha(77) })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            let (rect, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                            ui::round_mark(ui.painter(), rect.center(), 32.0, mark_fill, mark);
                            ui.add(Label::new(RichText::new(&text).font(ui::bold(18.0)).color(color)).extend());
                            let (rect, close) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
                            ui::cross_mark(ui.painter(), rect.center(), 16.0, color.gamma_multiply(0.75), 2.0);
                            close.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Close"));
                            if close.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                self.toast_closed = true;
                            }
                        });
                    });
            },
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tone {
    Good,
    Warn,
    Bad,
    Neutral,
}

/// What the toast says. steps: how many steps there are; checks: how many the step to do now has.
fn toast_text(feedback: Feedback, steps: usize, checks: usize) -> (Tone, String) {
    match feedback {
        Feedback::Passed { to, .. } if to == steps => (Tone::Good, "You built the whole game!".to_owned()),
        Feedback::Passed { from, to } if to - from == 1 => (Tone::Good, format!("Step {} passed!", from + 1)),
        Feedback::Passed { from, to } => (Tone::Good, format!("Steps {} to {to} passed!", from + 1)),
        Feedback::Broke { to, .. } => (Tone::Bad, format!("Step {} stopped passing", to + 1)),
        Feedback::Closer { passed, .. } => (Tone::Good, format!("Closer: {passed} of {checks} checks pass")),
        Feedback::Further { passed, .. } => (Tone::Warn, format!("{passed} of {checks} checks pass now")),
        Feedback::Same { passed, .. } => (Tone::Neutral, format!("Checked: {passed} of {checks} checks pass")),
    }
}

/// When the checks ran, in words that change as time goes by.
fn checked_text(seconds: u64) -> String {
    match seconds {
        0..10 => "Checked your code just now".to_owned(),
        10..60 => format!("Checked your code {seconds} seconds ago"),
        60..120 => "Checked your code a minute ago".to_owned(),
        120..3600 => format!("Checked your code {} minutes ago", seconds / 60),
        _ => "Checked your code over an hour ago".to_owned(),
    }
}

/// A square per step, filled in for the ones that work. The ones in new pop in, one after the other.
fn squares(ui: &mut Ui, count: usize, done: usize, new: Range<usize>, elapsed: f64) {
    let gap = 4.0;
    let size = ((ui.available_width() - gap * (count as f32 - 1.0)) / count as f32).min(26.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), size), Sense::hover());
    let mut moving = false;
    for index in 0..count {
        let square = Rect::from_min_size(rect.min + vec2(index as f32 * (size + gap), 0.0), vec2(size, size));
        if new.contains(&index) {
            let t = ((elapsed - 0.15 - (index - new.start) as f64 * 0.12) / 0.5) as f32;
            moving |= t < 1.0;
            if t > 0.0 {
                let scale = if t < 0.6 {
                    0.2 + 1.15 * theme::ease_out(t / 0.6)
                } else {
                    1.35 - 0.35 * theme::ease_out((t - 0.6) / 0.4)
                };
                ui.painter().rect_filled(Rect::from_center_size(square.center(), square.size() * scale), 6.0 * scale, theme::YELLOW);
                continue;
            }
        }
        if index < done && !new.contains(&index) {
            ui.painter().rect_filled(square, 6.0, theme::YELLOW);
        } else {
            ui::outline(ui.painter(), square, 6.0, 1.0, theme::CONTROL_EDGE);
        }
    }
    if moving {
        ui.ctx().request_repaint();
    }
}

/// The names of steps as a list in code: a, b and c.
fn names(steps: &[StepResult]) -> String {
    let names: Vec<String> = steps.iter().map(|step| format!("`{}`", step.name)).collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => names.join(""),
    }
}

/// The big, happy box when the last save made steps pass.
fn celebration(ui: &mut Ui, steps: &[StepResult], passed: Range<usize>, elapsed: f64) {
    let is_all = passed.end == steps.len();
    let title = if is_all {
        "You built the whole game!".to_owned()
    } else if passed.len() == 1 {
        format!("Step {} passed!", passed.start + 1)
    } else {
        format!("Steps {} to {} passed!", passed.start + 1, passed.end)
    };
    let next = passed.end + 1;
    let passed = &steps[passed];
    let mut mark = Pos2::ZERO;
    ui.scope(|ui| {
        ui.multiply_opacity(theme::ease_out((elapsed / 0.45) as f32));
        Frame::new()
            .fill(theme::GOOD_BACK)
            .stroke(Stroke::new(2.0, theme::GOOD))
            .corner_radius(14)
            .inner_margin(Margin { left: 16, right: 16, top: 12, bottom: 14 })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (rect, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
                    ui::round_mark(ui.painter(), rect.center(), 36.0, theme::GOOD, ui::Mark::Check);
                    mark = rect.center();
                    label(ui, &title, ui::bold(22.0), theme::GOOD_TEXT);
                });
                ui.add_space(2.0);
                let works = if passed.len() == 1 { "works" } else { "work" };
                ui::rich_label(ui, &format!("Your {} {works}. Every check passes.", names(passed)), 16.0, theme::GOOD_TEXT);
                if let Some(last) = passed.last() {
                    ui::rich_label(ui, &format!("**Try it in the game:** {}", last.try_it), 16.0, theme::GOOD_TEXT);
                }
                if !is_all {
                    label(ui, format!("Then go on with step {next} below."), ui::bold(16.0), theme::GOOD_TEXT);
                }
            });
    });
    confetti(ui.ctx(), mark, elapsed);
}

/// A burst of confetti from the check mark, a moment after the box shows.
fn confetti(ctx: &egui::Context, center: Pos2, elapsed: f64) {
    let t = ((elapsed - 0.25) / 1.1) as f32;
    if t >= 1.0 {
        return;
    }
    ctx.request_repaint();
    if t < 0.0 {
        return;
    }
    let painter = ctx.layer_painter(LayerId::new(Order::Middle, Id::new("confetti")));
    let colors = [theme::RED, theme::YELLOW, theme::BLUE, theme::PURPLE];
    let moved = theme::ease_out(t);
    let opacity = if t < 0.7 { 1.0 } else { 1.0 - (t - 0.7) / 0.3 };
    for index in 0..16 {
        let angle = index as f32 * TAU / 16.0;
        let place = center + vec2(angle.sin(), -angle.cos()) * 88.0 * moved;
        let turn = Rot2::from_angle(angle + moved * 3.0 * PI);
        let corners = [vec2(-3.5, -5.5), vec2(3.5, -5.5), vec2(3.5, 5.5), vec2(-3.5, 5.5)].map(|corner| place + turn * corner);
        painter.add(Shape::convex_polygon(corners.to_vec(), colors[index % 4].gamma_multiply(opacity), Stroke::NONE));
    }
}

/// A line about what the last save changed, when no step passed.
fn feedback_note(ui: &mut Ui, feedback: Feedback, steps: &[StepResult], current: usize) {
    let checks = steps.get(current).map_or(0, |step| step.checks.len());
    let file = |index: usize| steps.get(index).map_or("", |step| step.file);
    let (fill, color, text) = match feedback {
        Feedback::Passed { .. } => return,
        Feedback::Broke { to, .. } => (
            theme::BAD_BACK,
            theme::BAD_TEXT,
            format!(
                "**Step {} stopped passing.** It passed before your last save. Have a look at what changed in `{}`.",
                to + 1,
                file(to)
            ),
        ),
        Feedback::Closer { before, passed } => {
            (theme::GOOD_BACK, theme::GOOD_TEXT, format!("**Closer!** {passed} of {checks} checks pass now, up from {before}."))
        }
        Feedback::Further { before, passed } => (
            theme::WARN_BACK,
            theme::WARN_TEXT,
            format!("**{passed} of {checks} checks pass now, down from {before}.** Something in your last change made a check fail."),
        ),
        Feedback::Same { changed: true, .. } => (
            theme::PAGE,
            theme::TEXT,
            "**Checked your new code.** Your function gives different results now, but not the right ones yet.".to_owned(),
        ),
        Feedback::Same { changed: false, .. } => (
            theme::PAGE,
            theme::TEXT,
            format!("**Checked again:** the same results as before. Is your change saved in `{}`?", file(current)),
        ),
    };
    note(ui, fill, |ui| {
        ui::rich_label(ui, &text, 16.0, color);
    });
}

/// One segment per check: green for the ones that pass.
fn check_bar(ui: &mut Ui, step: &StepResult) {
    let count = step.checks.len().max(1) as f32;
    let gap = 3.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
    let width = (rect.width() - gap * (count - 1.0)) / count;
    for (index, check) in step.checks.iter().enumerate() {
        let segment = Rect::from_min_size(rect.min + vec2(index as f32 * (width + gap), 0.0), vec2(width, rect.height()));
        ui.painter().rect_filled(segment, 4.0, if check.passed() { theme::GOOD } else { theme::BAD_LIGHT });
    }
}

/// A button for a lesson: its short name, with ✓ once its quiz is done.
fn chip(ui: &mut Ui, lesson: &Lesson, done: bool) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(lesson.label.to_owned(), ui::bold(14.0), theme::TEXT);
    let mark = if done { 18.0 } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 26.0 + mark, 32.0), Sense::click());
    let edge = if response.hovered() {
        theme::ACCENT
    } else if done {
        theme::GOOD
    } else {
        theme::CONTROL_EDGE
    };
    let painter = ui.painter();
    painter.rect(rect, 16.0, theme::CONTROL, Stroke::new(1.0, edge), StrokeKind::Inside);
    if done {
        ui::check_mark(painter, pos2(rect.left() + 19.0, rect.center().y), 12.0, theme::GOOD_TEXT, 2.0);
    }
    painter.galley(pos2(rect.left() + 13.0 + mark, rect.center().y - galley.size().y / 2.0), galley, theme::TEXT);
    let name = if done { format!("{}, done", lesson.label) } else { lesson.label.to_owned() };
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &name));
    response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(lesson.title)
}

/// A rounded box across the panel.
fn note(ui: &mut Ui, fill: Color32, contents: impl FnOnce(&mut Ui)) {
    Frame::new().fill(fill).corner_radius(10).inner_margin(Margin::same(12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            contents(ui);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_toast_says_what_changed() {
        let say = |feedback| toast_text(feedback, 13, 5);
        assert_eq!(say(Feedback::Passed { from: 2, to: 3 }), (Tone::Good, "Step 3 passed!".to_owned()));
        assert_eq!(say(Feedback::Passed { from: 2, to: 5 }), (Tone::Good, "Steps 3 to 5 passed!".to_owned()));
        assert_eq!(say(Feedback::Passed { from: 2, to: 13 }), (Tone::Good, "You built the whole game!".to_owned()));
        assert_eq!(say(Feedback::Broke { from: 3, to: 1 }), (Tone::Bad, "Step 2 stopped passing".to_owned()));
        assert_eq!(say(Feedback::Closer { before: 1, passed: 3 }), (Tone::Good, "Closer: 3 of 5 checks pass".to_owned()));
        assert_eq!(say(Feedback::Further { before: 3, passed: 1 }), (Tone::Warn, "1 of 5 checks pass now".to_owned()));
        assert_eq!(say(Feedback::Same { passed: 2, changed: false }), (Tone::Neutral, "Checked: 2 of 5 checks pass".to_owned()));
    }

    #[test]
    fn says_when_the_checks_ran() {
        assert_eq!(checked_text(3), "Checked your code just now");
        assert_eq!(checked_text(25), "Checked your code 25 seconds ago");
        assert_eq!(checked_text(90), "Checked your code a minute ago");
        assert_eq!(checked_text(600), "Checked your code 10 minutes ago");
    }
}
