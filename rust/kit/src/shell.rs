//! The window that lists the games and opens them.

use eframe::egui::{self, Align2, CentralPanel, Frame, Margin, Painter, Rect, Sense, Stroke, TopBottomPanel, Ui, pos2, vec2};

use crate::quiz::Quizzes;
use crate::{lessons, theme, ui};

/// A game on the screen. It draws itself into ui and handles its own input.
pub trait Game {
    fn ui(&mut self, ui: &mut Ui);
}

/// What the list of games shows about a game.
#[derive(Clone, Copy)]
pub struct Meta {
    pub id: &'static str,
    pub title: &'static str,
    pub blurb: &'static str,
    /// Easier games get lower numbers and come first.
    pub order: u32,
    /// Draws a small picture of the game into a square.
    pub icon: fn(&Painter, Rect),
}

/// One game alone in a window, without the list. For tests.
pub struct Window<G: Game>(pub G);

impl<G: Game> eframe::App for Window<G> {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        CentralPanel::default().show(ctx, |ui| self.0.ui(ui));
    }
}

/// A game that can be opened from the list.
pub struct Entry {
    pub meta: Meta,
    pub make: Box<dyn Fn() -> Box<dyn Game>>,
}

pub struct PlayApp {
    entries: Vec<Entry>,
    open: Option<(usize, Box<dyn Game>)>,
    title: String,
    quizzes: Quizzes,
}

impl PlayApp {
    pub fn new(ctx: &egui::Context, mut entries: Vec<Entry>, start: Option<&str>) -> Self {
        ui::setup(ctx);
        entries.sort_by_key(|entry| entry.meta.order);
        let mut app = PlayApp { entries, open: None, title: String::new(), quizzes: Quizzes::default() };
        if let Some(id) = start {
            app.open(id);
        }
        app
    }

    /// Opens the game with this id. Returns false if there is none.
    pub fn open(&mut self, id: &str) -> bool {
        let Some(index) = self.entries.iter().position(|entry| entry.meta.id == id) else { return false };
        self.open = Some((index, (self.entries[index].make)()));
        true
    }

    pub fn open_game(&self) -> Option<&str> {
        self.open.as_ref().map(|(index, _)| self.entries[*index].meta.id)
    }

    /// The window with the lessons and quizzes.
    pub fn quizzes(&mut self) -> &mut Quizzes {
        &mut self.quizzes
    }
}

impl eframe::App for PlayApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let title = match &self.open {
            Some((index, _)) => format!("{} – Classic Games", self.entries[*index].meta.title),
            None => "Classic Games".to_owned(),
        };
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }

        if let Some((_, game)) = &mut self.open {
            let mut back = false;
            TopBottomPanel::top("bar")
                .frame(Frame::new().fill(theme::PAGE).inner_margin(Margin::symmetric(12, 6)))
                .show_separator_line(false)
                .show(ctx, |ui| back = ui::button(ui, "‹ All games", ui::Look::Plain, true).clicked());
            CentralPanel::default().show(ctx, |ui| game.ui(ui));
            if back {
                self.open = None;
            }
            return;
        }

        let mut chosen = None;
        let done = lessons::all().iter().filter(|lesson| self.quizzes.is_done(lesson.id)).count();
        CentralPanel::default().show(ctx, |ui| {
            let metas: Vec<Meta> = self.entries.iter().map(|entry| entry.meta).collect();
            chosen = home(ui, "Classic Games", "Pick a game and play.", Some(done), &metas, 0.0, |_, _, _| {});
        });
        match chosen {
            Some(Picked::Game(index)) => self.open = Some((index, (self.entries[index].make)())),
            Some(Picked::Quizzes) => self.quizzes.open_all(),
            None => {}
        }
        self.quizzes.show(ctx);
    }
}

/// What was clicked in the list of games.
pub enum Picked {
    Game(usize),
    Quizzes,
}

/// The list of games as cards. extra draws more on a card, below the blurb,
/// in a strip extra_height tall. quizzes_done, when there is one, shows the
/// button for the quizzes on the basics, with how many of them are done.
pub fn home(
    ui: &mut Ui,
    title: &str,
    intro: &str,
    quizzes_done: Option<usize>,
    games: &[Meta],
    extra_height: f32,
    extra: impl Fn(&Painter, Rect, usize),
) -> Option<Picked> {
    let mut chosen = None;
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let full = ui.max_rect();
        let content = full.width().min(1040.0) - 64.0;
        let left = full.center().x - content / 2.0;
        let painter = ui.painter().clone();
        let mut y = full.top() + 40.0;
        y = painter.text(pos2(left, y), Align2::LEFT_TOP, title, ui::bold(44.0), theme::TEXT).bottom() + 10.0;
        y = ui::wrapped(&painter, pos2(left, y), intro, ui::regular(17.0), theme::MUTED, content.min(680.0)).bottom() + 24.0;
        if let Some(done) = quizzes_done {
            let rect = egui::Rect::from_min_size(pos2(left, y), vec2(content, 72.0));
            if quizzes_button(ui, rect, done) {
                chosen = Some(Picked::Quizzes);
            }
            y = rect.bottom() + 24.0;
        }

        let columns = ((content + 16.0) / (320.0 + 16.0)).floor().max(1.0) as usize;
        let card_width = (content - 16.0 * (columns as f32 - 1.0)) / columns as f32;
        let text_width = card_width - 16.0 - 72.0 - 16.0 - 16.0;
        let blurb_height = games
            .iter()
            .map(|meta| painter.layout(meta.blurb.to_owned(), ui::regular(15.0), theme::MUTED, text_width).size().y)
            .fold(0.0, f32::max);
        let card_height = (14.0 + 28.0 + blurb_height + extra_height + 18.0).max(104.0);

        for (index, meta) in games.iter().enumerate() {
            let (row, col) = (index / columns, index % columns);
            let rect = egui::Rect::from_min_size(
                pos2(left + col as f32 * (card_width + 16.0), y + row as f32 * (card_height + 16.0)),
                vec2(card_width, card_height),
            );
            let response = ui.interact(rect, ui.id().with(meta.id), Sense::click());
            let edge = if response.hovered() { theme::ACCENT } else { theme::CONTROL_EDGE };
            painter.rect_filled(rect, 14.0, theme::CONTROL);
            painter.rect_stroke(rect, 14.0, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
            (meta.icon)(&painter, egui::Rect::from_min_size(rect.min + vec2(16.0, 16.0), vec2(72.0, 72.0)));
            let text_left = rect.left() + 16.0 + 72.0 + 16.0;
            let title_rect = painter.text(pos2(text_left, rect.top() + 14.0), Align2::LEFT_TOP, meta.title, ui::bold(20.0), theme::TEXT);
            let blurb = ui::wrapped(&painter, pos2(text_left, title_rect.bottom() + 4.0), meta.blurb, ui::regular(15.0), theme::MUTED, text_width);
            extra(&painter, egui::Rect::from_min_size(pos2(text_left, blurb.bottom() + 6.0), vec2(text_width, extra_height)), index);
            if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                chosen = Some(Picked::Game(index));
            }
        }
        let rows = games.len().div_ceil(columns);
        ui.allocate_space(vec2(content, y - full.top() + rows as f32 * (card_height + 16.0) + 24.0));
    });
    chosen
}

/// A wide button for the quizzes on the basics. Returns true when clicked.
fn quizzes_button(ui: &mut Ui, rect: Rect, done: usize) -> bool {
    let response = ui.interact(rect, ui.id().with("quizzes"), Sense::click());
    let edge = if response.hovered() { theme::ACCENT } else { theme::CONTROL_EDGE };
    let painter = ui.painter();
    painter.rect_filled(rect, 14.0, theme::CONTROL);
    painter.rect_stroke(rect, 14.0, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let mark = pos2(rect.left() + 16.0 + 20.0, rect.center().y);
    ui::round_mark(painter, mark, 40.0, theme::ACCENT, ui::Mark::Check);
    let text_left = mark.x + 20.0 + 16.0;
    let count = format!("{done} of {} done", lessons::all().len());
    let count_rect = painter.text(pos2(rect.right() - 20.0, rect.center().y), Align2::RIGHT_CENTER, count, ui::regular(15.0), theme::MUTED);
    let width = count_rect.left() - 16.0 - text_left;
    let title = painter.text(pos2(text_left, rect.top() + 14.0), Align2::LEFT_TOP, "Quizzes on the basics", ui::bold(18.0), theme::ACCENT);
    ui::wrapped(
        painter,
        pos2(text_left, title.bottom() + 2.0),
        "New to .map(), .filter() or loops? Short lessons with a quiz, whenever you like.",
        ui::regular(15.0),
        theme::MUTED,
        width,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Quizzes on the basics"));
    response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Opens the window with every game in entries, or straight into the one called start.
pub fn play(entries: Vec<Entry>, start: Option<String>) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Classic Games")
            .with_inner_size([1040.0, 780.0])
            .with_min_inner_size([560.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native(
        "classic-games",
        options,
        Box::new(move |cc| Ok(Box::new(PlayApp::new(&cc.egui_ctx, entries, start.as_deref())))),
    )
}
