"""Opens the window, shows the list of games, and runs the one you pick.

In learning mode it also runs the checks of the learner's code, shows them in
the guide beside the game, and starts afresh whenever a step file is saved.
"""

from __future__ import annotations

import importlib
import sys
import time
import traceback
from collections import Counter
from pathlib import Path
from types import ModuleType

import pygame

from games import all_games
from games.shared import storage, theme, ui
from games.shared.app import GameApp
from games.shared.checks import Progress, measure
from games.shared.feedback import Snapshot, compare, snapshot_of
from games.shared.guide import Guide
from games.shared.lesson_window import LessonWindow

ROOT = Path(__file__).resolve().parents[2]
BAR = 44
GUIDE_WIDTH = 420


def learner_files(game_id: str) -> list[Path]:
    return sorted((ROOT / "learn" / game_id).glob("*.py"))


def where_in_learner_code(error: BaseException) -> str:
    """The learner's file and line an error came from, if it came from one."""
    frames = [frame for frame in traceback.extract_tb(error.__traceback__) if is_learner_file(Path(frame.filename))]
    if frames:
        if isinstance(error, RecursionError):
            # The function that kept calling itself fills the traceback: name
            # it, not whatever it happened to call last.
            counts = Counter((frame.filename, frame.lineno) for frame in frames)
            frame = next(frame for frame in frames if counts[(frame.filename, frame.lineno)] == max(counts.values()))
        else:
            frame = frames[-1]
        return f"{Path(frame.filename).relative_to(ROOT)}, line {frame.lineno}\n"
    if isinstance(error, SyntaxError) and error.filename:
        return f"{Path(error.filename).name}, line {error.lineno}\n"
    return ""


def is_learner_file(path: Path) -> bool:
    return "learn" in path.parts and path.name.startswith("step")


def describe_crash(error: BaseException) -> str:
    if isinstance(error, SyntaxError):
        where = Path(error.filename or "").name
        return f"{where}, line {error.lineno}\nSyntaxError: {error.msg}"
    if isinstance(error, RecursionError):
        message = "RecursionError: a function kept calling itself and never stopped"
    else:
        message = f"{type(error).__name__}: {error}"
    return where_in_learner_code(error) + message


def load_learner(game_id: str, fresh: bool) -> ModuleType:
    """Imports learn/<game_id>/, reloading every step file in order if fresh."""
    package_name = f"learn.{game_id}"
    if fresh:
        for path in learner_files(game_id):
            name = f"{package_name}.{path.stem}"
            if path.stem.startswith("step") and name in sys.modules:
                importlib.reload(sys.modules[name])
        if package_name in sys.modules:
            return importlib.reload(sys.modules[package_name])
    return importlib.import_module(package_name)


def learner_progress(game_id: str, rules: ModuleType) -> Progress:
    steps = importlib.import_module(f"learn.{game_id}.steps").STEPS
    return measure(steps, rules)


class Runner:
    def __init__(self, learn: bool, game_id: str | None = None, size: tuple[int, int] | None = None):
        pygame.init()
        pygame.key.set_repeat(260, 45)
        self.learn = learn
        if learn:
            storage.PATH = storage.PATH.with_name("python-learn.json")
            # Saves can come faster than file times change: never load a stale .pyc.
            sys.dont_write_bytecode = True
        self.site_title = "Build Classic Games" if learn else "Classic Games"
        if size is None:
            wanted = (1440, 820) if learn else (1040, 760)
            desktop = (pygame.display.get_desktop_sizes() or [wanted])[0]
            size = (min(wanted[0], desktop[0] - 40), min(wanted[1], desktop[1] - 80))
        self.screen = pygame.display.set_mode(size, pygame.RESIZABLE)
        self.clock = pygame.time.Clock()
        self.games = all_games()
        #: The lessons and their quizzes, in learning mode.
        self.lessons = LessonWindow() if learn else None
        self.guide = Guide(self.lessons)
        self.back = ui.Button("‹ All games", self.show_home)
        self.quizzes = ui.Button("Quizzes on the basics", self.lessons.open_all if self.lessons else lambda: None)
        self.home_scroll = 0
        self.home_scroll_limit = 0
        self.home_cards: list[tuple[pygame.Rect, str]] = []
        self.home_progress: dict[str, Progress | None] = {}
        self.game_id: str | None = None
        self.app: GameApp | None = None
        self.rules: ModuleType | None = None
        self.progress: Progress | None = None
        self.crash: str | None = None
        self.load_error: str | None = None
        #: The results before the last reload, to tell what a save changed.
        self.snapshot: Snapshot | None = None
        #: When the checks last ran, as hours:minutes:seconds.
        self.checked_at = ""
        self.mtimes: dict[Path, float] = {}
        self.running = True
        if game_id:
            self.open(game_id)
        else:
            self.show_home()

    # Screens

    def show_home(self) -> None:
        self.game_id = None
        self.app = None
        pygame.display.set_caption(self.site_title)
        if self.learn:
            self.home_progress = {}
            for game_id, _ in self.games:
                try:
                    self.home_progress[game_id] = learner_progress(game_id, load_learner(game_id, fresh=False))
                except Exception:
                    self.home_progress[game_id] = None

    def open(self, game_id: str) -> None:
        ids = [game for game, _ in self.games]
        if game_id not in ids:
            raise SystemExit(f"No game called {game_id!r}. Choose one of: {', '.join(ids)}")
        self.game_id = game_id
        meta = dict(self.games)[game_id]
        pygame.display.set_caption(f"{meta.title} · {self.site_title}")
        if self.learn:
            self.mtimes = self.read_mtimes()
            self.snapshot = None
            self.reload(fresh=False)
        else:
            self.rules = importlib.import_module(f"games.{game_id}.game")
            self.start_app()

    def start_app(self) -> None:
        try:
            app_module = importlib.import_module(f"games.{self.game_id}.app")
            self.app = app_module.App(self.rules)
            self.crash = None
        except Exception as error:
            self.app = None
            self.crash = describe_crash(error)

    def reload(self, fresh: bool) -> None:
        assert self.game_id
        try:
            self.rules = load_learner(self.game_id, fresh)
            self.load_error = None
        except Exception as error:
            self.rules = None
            self.progress = None
            self.app = None
            self.load_error = describe_crash(error)
            self.crash = self.load_error
            self.guide.tell(None)
            return
        self.progress = learner_progress(self.game_id, self.rules)
        self.checked_at = time.strftime("%H:%M:%S")
        # Say what the save changed, compared with the last results that ran,
        # but nothing when the game has only just opened.
        now = snapshot_of(self.progress)
        self.guide.tell(compare(self.snapshot, now, len(self.progress.steps)) if fresh else None)
        self.snapshot = now
        self.start_app()

    def read_mtimes(self) -> dict[Path, float]:
        return {path: path.stat().st_mtime for path in learner_files(self.game_id or "")}

    # The loop

    def run(self) -> None:
        while self.running:
            seconds = self.clock.tick(60) / 1000
            self.step(pygame.event.get(), seconds)
            pygame.display.flip()
        pygame.quit()

    def step(self, events: list[pygame.event.Event], seconds: float) -> None:
        """Handles events, moves the game on by `seconds`, and draws a frame."""
        for event in events:
            if event.type == pygame.QUIT:
                self.running = False
            elif event.type == pygame.VIDEORESIZE:
                self.screen = pygame.display.get_surface()
            elif self.lessons and self.lessons.handle_event(event):
                pass
            elif self.game_id is None:
                self.handle_home(event)
            elif self.back.handle(event) or (self.learn and self.guide.handle_event(event)):
                pass
            else:
                self.guarded(lambda: self.app and self.app.handle_event(event))
        if self.game_id and self.learn:
            mtimes = self.read_mtimes()
            if mtimes != self.mtimes:
                self.mtimes = mtimes
                self.reload(fresh=True)
        if self.game_id:
            self.guarded(lambda: self.app and self.app.update(min(seconds, 0.1)))
        if self.learn:
            self.guide.update(seconds)
        self.draw()

    def guarded(self, action) -> None:
        """Runs part of the game, and shows the crash screen if the learner's code fails."""
        try:
            action()
        except Exception as error:
            self.crash = describe_crash(error)
            self.app = None

    # Drawing

    def draw(self) -> None:
        self.screen.fill(theme.PAGE)
        if self.game_id is None:
            self.draw_home()
        else:
            self.draw_game()
        if self.lessons:
            self.lessons.draw(self.screen)

    def draw_game(self) -> None:
        width, height = self.screen.get_size()
        guide_width = min(GUIDE_WIDTH, width // 3) if self.learn else 0
        self.back.rect = pygame.Rect(12, 6, self.back.width(), 32)
        self.back.draw(self.screen)
        area = pygame.Rect(0, BAR, width - guide_width, height - BAR)
        if self.app:
            self.guarded(lambda: self.app.draw(self.screen, area.inflate(-48, -24)))
            # A game that crashed partway through drawing can leave a clip area behind.
            self.screen.set_clip(None)
        if self.crash:
            self.draw_crash(area)
        if self.learn:
            guide = pygame.Rect(width - guide_width, 0, guide_width, height)
            self.guide.draw(self.screen, guide, self.game_id, self.progress, self.load_error, self.checked_at)
            self.guide.draw_toast(self.screen, area, self.progress)

    def draw_crash(self, area: pygame.Rect) -> None:
        self.screen.fill(theme.PAGE, area)
        width = min(560, area.width - 64)
        x = area.centerx - width // 2
        y = area.centery - 120
        y = ui.text(self.screen, "The game crashed", 30, theme.TEXT, (x, y), bold=True).bottom + 14
        box = pygame.Rect(x, y, width, 0)
        body_height = ui.text(pygame.Surface((width - 32, 600)), self.crash or "", 15, theme.TEXT, (0, 0), mono=True, wrap=width - 32).height
        box.height = body_height + 28
        pygame.draw.rect(self.screen, theme.CONTROL, box, border_radius=10)
        ui.text(self.screen, self.crash or "", 15, theme.TEXT, (x + 16, y + 14), mono=True, wrap=width - 32)
        message = "That happens to everyone. Fix the function you're working on and save it: the game starts again by itself."
        if not self.learn:
            message = "Something went wrong in the game."
        ui.text(self.screen, message, 16, theme.TEXT, (x, box.bottom + 14), wrap=width)

    def handle_home(self, event: pygame.event.Event) -> None:
        if event.type == pygame.MOUSEWHEEL:
            self.home_scroll = min(self.home_scroll_limit, max(0, self.home_scroll - event.y * 40))
        elif self.learn and self.quizzes.handle(event):
            pass
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            for rect, game_id in self.home_cards:
                if rect.collidepoint(event.pos):
                    self.open(game_id)
                    return

    def draw_home(self) -> None:
        width, _ = self.screen.get_size()
        content = min(width - 64, 1040)
        left = (width - content) // 2
        y = 40 - self.home_scroll
        title = "Build classic games" if self.learn else "Classic Games"
        intro = (
            "Pick a game. You write its rules one small function at a time, and after each one "
            "the game can do something new. Games near the top are the easiest."
            if self.learn
            else "Pick a game and play. Want to build them yourself? Run python learn.py."
        )
        y = ui.text(self.screen, title, 44, theme.TEXT, (left, y), bold=True).bottom + 8
        y = ui.text(self.screen, intro, 17, theme.MUTED, (left, y), wrap=min(content, 680)).bottom + 28
        if self.learn:
            y = self.draw_quizzes_button(left, y - 14, content) + 28
        columns = max(1, (content + 16) // (320 + 16))
        card_width = (content - 16 * (columns - 1)) // columns
        text_width = card_width - 16 - 72 - 16 - 16
        blurb_height = max((ui.text(pygame.Surface((1, 1)), meta.blurb, 15, theme.MUTED, (0, 0), wrap=text_width).height for _, meta in self.games), default=0)
        card_height = max(104, 14 + 28 + blurb_height + (36 if self.learn else 0) + 14)
        self.home_cards = []
        mouse = pygame.mouse.get_pos()
        for index, (game_id, meta) in enumerate(self.games):
            rect = pygame.Rect(
                left + (index % columns) * (card_width + 16),
                y + (index // columns) * (card_height + 16),
                card_width,
                card_height,
            )
            self.home_cards.append((rect, game_id))
            hovered = rect.collidepoint(mouse)
            pygame.draw.rect(self.screen, theme.CONTROL, rect, border_radius=16)
            pygame.draw.rect(self.screen, theme.ACCENT if hovered else theme.CONTROL_EDGE, rect, width=1, border_radius=16)
            icon = pygame.Rect(rect.x + 16, rect.y + 16, 72, 72)
            pygame.draw.rect(self.screen, theme.BOARD, icon, border_radius=12)
            if meta.draw_icon:
                meta.draw_icon(self.screen, icon)
            text_left = icon.right + 16
            text_width = rect.right - 16 - text_left
            line = ui.text(self.screen, meta.title, 19, theme.TEXT, (text_left, rect.y + 14), bold=True).bottom + 4
            line = ui.text(self.screen, meta.blurb, 15, theme.MUTED, (text_left, line), wrap=text_width).bottom
            if self.learn:
                progress = self.home_progress.get(game_id)
                if progress is None:
                    label, done, total = "Your code has an error", 0, 1
                else:
                    done, total = progress.finished, len(progress.steps)
                    label = f"All {total} steps done" if done == total else f"{done} of {total} steps done"
                bar = pygame.Rect(text_left, rect.bottom - 26, 90, 8)
                pygame.draw.rect(self.screen, theme.PAGE, bar, border_radius=4)
                pygame.draw.rect(self.screen, theme.YELLOW, (bar.x, bar.y, bar.width * done // max(1, total), bar.height), border_radius=4)
                ui.text(self.screen, label, 14, theme.MUTED, (bar.right + 8, bar.centery), "midleft")
        # Scroll no further than the last row of cards, plus a margin.
        rows = -(-len(self.games) // columns)
        bottom = y + self.home_scroll + rows * (card_height + 16) + 24
        self.home_scroll_limit = max(0, bottom - self.screen.get_height())
        self.home_scroll = min(self.home_scroll, self.home_scroll_limit)


    def draw_quizzes_button(self, left: int, y: int, width: int) -> int:
        """The button that opens the lessons, with a line about them. Returns its bottom."""
        self.quizzes.rect = pygame.Rect(left, y, self.quizzes.width(), 40)
        self.quizzes.draw(self.screen)
        pygame.draw.rect(self.screen, theme.ACCENT, self.quizzes.rect, width=1, border_radius=10)
        about = "New to list comprehensions, range or loops? Short lessons with a quiz, whenever you like."
        room = width - self.quizzes.rect.width - 12
        if ui.text_size(about, 16)[0] <= room:
            ui.text(self.screen, about, 16, theme.MUTED, (self.quizzes.rect.right + 12, self.quizzes.rect.centery), "midleft")
            return self.quizzes.rect.bottom
        return ui.text(self.screen, about, 16, theme.MUTED, (left, self.quizzes.rect.bottom + 8), wrap=width).bottom


def print_progress(game_id: str) -> None:
    """learn.py <game> --check: the current step and its checks, in the terminal."""
    try:
        progress = learner_progress(game_id, load_learner(game_id, fresh=False))
    except Exception as error:
        print(f"Python can't run your code yet:\n{describe_crash(error)}")
        return
    done = progress.finished
    print(f"{done} of {len(progress.steps)} steps done")
    if done == len(progress.steps):
        print("You built it!")
        return
    current = progress.steps[done]
    print(f"\nStep {done + 1}: {current.step.name}\n{current.step.goal}\nOpen learn/{game_id}/{current.step.file}\n")
    for result in current.checks:
        print(("  Pass  " if result.passed else "  Fail  ") + result.check.call)
    failed = next(result for result in current.checks if not result.passed)
    for label, value in [*failed.check.context, ("should be", failed.check.expected), ("your result", failed.got)]:
        print(f"\n{label}:\n" + "\n".join("    " + line for line in value.split("\n")))


def main(args: list[str], learn: bool) -> None:
    names = [arg for arg in args if not arg.startswith("-")]
    if "--check" in args:
        if not names:
            raise SystemExit("Which game? For example: python learn.py samegame --check")
        print_progress(names[0])
        return
    Runner(learn, names[0] if names else None).run()
