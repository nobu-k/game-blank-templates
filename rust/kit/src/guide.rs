//! The panel beside the game in learning mode: the step to do now, and its checks.

use eframe::egui::{self, Frame, Label, Margin, RichText, Sense, Ui, vec2};

use crate::checks::Progress;
use crate::{theme, ui};

/// What learning mode is doing with the learner's code.
pub enum Status<'a> {
    Ready,
    Building,
    BuildFailed(&'a str),
}

#[derive(Default)]
pub struct Guide {
    hint_open: bool,
    shown: Option<usize>,
}

fn label(ui: &mut Ui, text: impl Into<String>, font: egui::FontId, color: egui::Color32) {
    ui.add(Label::new(RichText::new(text.into()).font(font).color(color)).wrap());
}

impl Guide {
    /// folder is where the step files are, such as "learn/samegame/src".
    pub fn ui(&mut self, ui: &mut Ui, folder: &str, progress: &Progress, status: Status) {
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            Frame::new().inner_margin(Margin::same(24)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 6.0;
                self.contents(ui, folder, progress, status);
            });
        });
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

        let steps = &progress.steps;
        let done = progress.finished();
        if self.shown != Some(done) {
            self.shown = Some(done);
            self.hint_open = false;
        }

        // A square per step, filled in for the ones that work.
        let gap = 4.0;
        let size = ((ui.available_width() - gap * (steps.len() as f32 - 1.0)) / steps.len() as f32).min(26.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), size), Sense::hover());
        for index in 0..steps.len() {
            let square = egui::Rect::from_min_size(rect.min + vec2(index as f32 * (size + gap), 0.0), vec2(size, size));
            if index < done {
                ui.painter().rect_filled(square, 6.0, theme::YELLOW);
            } else {
                ui::outline(ui.painter(), square, 6.0, 1.0, theme::CONTROL_EDGE);
            }
        }
        label(ui, format!("{done} of {} steps done", steps.len()), ui::regular(14.0), theme::MUTED);
        ui.add_space(10.0);

        if done > 0 {
            let finished = &steps[done - 1];
            note(ui, theme::NOTE, |ui| {
                label(ui, format!("{} works!", finished.name), ui::bold(16.0), theme::NOTE_TEXT);
                label(ui, finished.try_it, ui::regular(16.0), theme::NOTE_TEXT);
            });
            ui.add_space(16.0);
        }

        if done == steps.len() {
            label(ui, "You built it!", ui::bold(24.0), theme::TEXT);
            label(
                ui,
                "The rules of this game now run on your code. Pick another game from the list in rust/README.md.",
                ui::regular(16.0),
                theme::TEXT,
            );
            return;
        }

        let current = &steps[done];
        label(ui, format!("Step {}: {}", done + 1, current.name), ui::bold(22.0), theme::TEXT);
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
        ui.add_space(14.0);

        label(ui, "Checks", ui::bold(17.0), theme::TEXT);
        let first_failed = current.checks.iter().position(|check| !check.passed());
        for (index, result) in current.checks.iter().enumerate() {
            ui.horizontal_top(|ui| {
                let (mark, color) = if result.passed() { ("Pass", theme::PASS) } else { ("Fail", theme::FAIL) };
                ui.add_sized(vec2(38.0, 18.0), Label::new(RichText::new(mark).font(ui::bold(14.0)).color(color)));
                label(ui, &result.call, ui::mono(14.0), theme::TEXT);
            });
            if Some(index) == first_failed {
                ui.horizontal_top(|ui| {
                    ui.add_space(46.0);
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
        if toggle.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            self.hint_open = !self.hint_open;
        }
        if self.hint_open {
            label(ui, current.hint, ui::regular(16.0), theme::TEXT);
        }
    }
}

/// A rounded box across the panel.
fn note(ui: &mut Ui, fill: egui::Color32, contents: impl FnOnce(&mut Ui)) {
    Frame::new().fill(fill).corner_radius(10).inner_margin(Margin::same(12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            contents(ui);
        });
    });
}
