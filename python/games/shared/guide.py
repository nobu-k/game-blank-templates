"""The panel beside the game in learning mode: the step to do now, what the
last save changed, the lessons that help with the step, and its checks. It
also draws a short message about the last save over the game."""

from __future__ import annotations

import math
from typing import TYPE_CHECKING, Sequence

import pygame

from games.shared import theme, ui
from games.shared.checks import Progress, StepResult
from games.shared.feedback import Broke, Closer, Feedback, Further, Passed, Same
from games.shared.uses import lessons_for_step

if TYPE_CHECKING:
    from games.shared.lesson_window import LessonWindow

PAD = 24
#: How many seconds the message over the game stays, after a step passed and after anything else.
TOAST_PASSED, TOAST_OTHER = 8.0, 5.0
#: The background, text and strong color of each tone of message.
TONES = {
    "good": (theme.GOOD_BACK, theme.GOOD_TEXT, theme.GOOD),
    "warn": (theme.WARN_BACK, theme.WARN_TEXT, theme.WARN_TEXT),
    "bad": (theme.BAD_BACK, theme.BAD_TEXT, theme.BAD),
    "neutral": (theme.PAGE, theme.TEXT, theme.MUTED),
}
TOAST_MARKS = {"good": "check", "warn": "bang", "bad": "bang", "neutral": "again"}
CONFETTI = [theme.RED, theme.YELLOW, theme.BLUE, theme.PURPLE]


def step_names(steps: Sequence[StepResult]) -> str:
    """The names of steps, as code in a list: `a`, `b` and `c`."""
    names = [f"`{each.step.name}`" for each in steps]
    return names[0] if len(names) == 1 else ", ".join(names[:-1]) + " and " + names[-1]


def toast_message(news: Feedback, progress: Progress) -> tuple[str, str]:
    """The tone ("good", "warn", "bad" or "neutral") and the words of the
    message over the game."""
    steps = progress.steps
    checks = len(steps[progress.finished].checks) if progress.finished < len(steps) else 0
    if isinstance(news, Passed):
        if news.now == len(steps):
            return "good", "You built the whole game!"
        if news.now - news.before == 1:
            return "good", f"Step {news.before + 1} passed!"
        return "good", f"Steps {news.before + 1} to {news.now} passed!"
    if isinstance(news, Broke):
        return "bad", f"Step {news.now + 1} stopped passing"
    if isinstance(news, Closer):
        return "good", f"Closer: {news.now} of {checks} checks pass"
    if isinstance(news, Further):
        return "warn", f"{news.now} of {checks} checks pass now"
    return "neutral", f"Checked: {news.passed} of {checks} checks pass"


def note_message(news: Feedback, folder: str, progress: Progress) -> tuple[str, str] | None:
    """The tone and the words of the note in the guide about the last save,
    when it made no step pass."""
    steps = progress.steps
    current = steps[progress.finished] if progress.finished < len(steps) else None
    checks = len(current.checks) if current else 0
    if isinstance(news, Broke):
        file = f"learn/{folder}/{steps[news.now].step.file}"
        return "bad", f"**Step {news.now + 1} stopped passing.** It passed before your last save. Have a look at what changed in `{file}`."
    if isinstance(news, Closer):
        return "good", f"**Closer!** {news.now} of {checks} checks pass now, up from {news.before}."
    if isinstance(news, Further):
        return "warn", f"**{news.now} of {checks} checks pass now, down from {news.before}.** Something in your last change made a check fail."
    if isinstance(news, Same) and news.changed:
        return "neutral", "**Checked your new code.** Your function gives different results now, but not the right ones yet."
    if isinstance(news, Same) and current:
        return "neutral", f"**Checked again:** the same results as before. Is your change saved in `learn/{folder}/{current.step.file}`?"
    return None


class Guide:
    def __init__(self, lessons: LessonWindow | None = None) -> None:
        self.scroll = 0
        self.content_height = 0
        self.hint_open = False
        self.rect = pygame.Rect(0, 0, 0, 0)
        self.step_shown = -1
        #: The window that chips and the link at the bottom open.
        self.lessons = lessons
        #: What the last save changed, and how many seconds ago that was.
        self.news: Feedback | None = None
        self.age = 0.0
        self.toast_closed = False
        self.toast_rect = pygame.Rect(0, 0, 0, 0)
        self.toast_close_rect = pygame.Rect(0, 0, 0, 0)
        # What can be clicked, on the page that scrolls.
        self.hint_rect = pygame.Rect(0, 0, 0, 0)
        self.chips: list[tuple[pygame.Rect, str]] = []
        self.all_lessons: list[pygame.Rect] = []
        self.checked_at = ""

    def tell(self, news: Feedback | None) -> None:
        """Shows what the last save changed, from now until the next one."""
        self.news = news
        self.age = 0.0
        self.toast_closed = False

    def update(self, seconds: float) -> None:
        self.age += seconds

    def toast_time(self) -> float:
        return TOAST_PASSED if isinstance(self.news, Passed) else TOAST_OTHER

    def toast_showing(self) -> bool:
        return self.news is not None and not self.toast_closed and self.age < self.toast_time()

    def handle_event(self, event: pygame.event.Event) -> bool:
        clicked = event.type == pygame.MOUSEBUTTONDOWN and event.button == 1
        if clicked and self.toast_showing() and self.toast_rect.collidepoint(event.pos):
            if self.toast_close_rect.collidepoint(event.pos):
                self.toast_closed = True
            else:
                self.scroll = 0
            return True
        if event.type == pygame.MOUSEWHEEL and self.rect.collidepoint(pygame.mouse.get_pos()):
            self.scroll = max(0, min(self.scroll - event.y * 40, self.content_height - self.rect.height))
            return True
        if clicked and self.rect.collidepoint(event.pos):
            spot = (event.pos[0] - self.rect.x, event.pos[1] - self.rect.y + self.scroll)
            if self.hint_rect.collidepoint(spot):
                self.hint_open = not self.hint_open
            for rect, lesson_id in self.chips:
                if rect.collidepoint(spot) and self.lessons:
                    self.lessons.open_lesson(lesson_id)
            if any(rect.collidepoint(spot) for rect in self.all_lessons) and self.lessons:
                self.lessons.open_all()
            return True
        return False

    # The panel

    def draw(
        self,
        surface: pygame.Surface,
        rect: pygame.Rect,
        folder: str,
        progress: Progress | None,
        error: str | None,
        checked_at: str = "",
    ) -> None:
        """Draws the guide into rect. checked_at is the time the checks ran."""
        self.rect = rect
        self.checked_at = checked_at
        page = pygame.Surface((rect.width, 4000))
        page.fill(theme.CONTROL)
        width = rect.width - PAD * 2
        y = PAD
        self.chips = []
        self.hint_rect = pygame.Rect(0, 0, 0, 0)

        if error or progress is None:
            y = ui.text(page, "Python can't run your code yet", 22, theme.TEXT, (PAD, y), bold=True, wrap=width).bottom + 10
            y = ui.text(page, error or "", 14, theme.FAIL, (PAD, y), mono=True, wrap=width).bottom + 10
            y = ui.text(page, "Fix it and save: the game starts again by itself.", 16, theme.TEXT, (PAD, y), wrap=width).bottom
            self._finish(surface, page, self.draw_all_lessons_link(page, y, width))
            return

        steps = progress.steps
        done = progress.finished
        if done != self.step_shown:
            self.step_shown, self.hint_open, self.scroll = done, False, 0
        news = self.news

        y = self.draw_squares(page, y, width, len(steps), done)
        y = ui.text(page, f"{done} of {len(steps)} steps done", 14, theme.MUTED, (PAD, y)).bottom + 16

        confetti_at = None
        if isinstance(news, Passed) and news.now <= len(steps):
            confetti_at = (PAD + 16 + 18, y + 12 + 18)
            y = self.draw_celebration(page, y, width, news, steps) + 22
        else:
            message = note_message(news, folder, progress) if news else None
            if message:
                y = self.draw_note(page, y, width, *message) + 14
            if done > 0:
                finished = steps[done - 1].step
                y = self.draw_note(page, y, width, "yellow", f"**`{finished.name}` works!** {finished.try_it}") + 22

        if done == len(steps):
            y = ui.text(page, "You built it!", 24, theme.TEXT, (PAD, y), bold=True).bottom + 8
            y = ui.text(page, "The rules of this game now run on your code. Go back to all games and pick the next one.", 16, theme.TEXT, (PAD, y), wrap=width).bottom
        else:
            y = self.draw_step(page, y, width, folder, steps[done], done)
        y = self.draw_all_lessons_link(page, y, width)
        if confetti_at:
            self.draw_confetti(page, confetti_at)
        self._finish(surface, page, y)

    def draw_squares(self, page: pygame.Surface, y: int, width: int, count: int, done: int) -> int:
        """A square for each step, filled for the done ones. Squares that the
        last save filled pop in, one after another."""
        gap = 4
        size = min(26, (width - gap * (count - 1)) // count)
        news = self.news
        for index in range(count):
            box = pygame.Rect(PAD + index * (size + gap), y, size, size)
            if isinstance(news, Passed) and news.before <= index < news.now:
                t = (self.age - 0.15 - (index - news.before) * 0.12) / 0.5
                if t < 1:
                    t = max(0.0, t)
                    grow = 0.2 + 1.15 * theme.ease_out(t / 0.6) if t < 0.6 else 1.35 - 0.35 * theme.ease_out((t - 0.6) / 0.4)
                    popped = pygame.Rect(0, 0, round(size * grow), round(size * grow))
                    popped.center = box.center
                    radius = max(1, round(6 * grow))
                    pygame.draw.rect(page, theme.mix(theme.CONTROL, theme.YELLOW, t), popped, border_radius=radius)
                    pygame.draw.rect(page, theme.mix(theme.CONTROL_EDGE, theme.YELLOW, t), popped, width=1, border_radius=radius)
                    continue
            if index < done:
                pygame.draw.rect(page, theme.YELLOW, box, border_radius=6)
            else:
                pygame.draw.rect(page, theme.CONTROL_EDGE, box, width=1, border_radius=6)
        return y + size + 8

    def draw_note(self, page: pygame.Surface, y: int, width: int, tone: str, message: str) -> int:
        """A message on a rounded background, popping in when it is news."""
        if tone == "yellow":
            fill, color = theme.NOTE, theme.NOTE_TEXT
        else:
            fill, color = TONES[tone][0], TONES[tone][1]
        height = ui.rich_size(message, 16, width - 28)[1] + 20
        card = pygame.Surface((width, height), pygame.SRCALPHA)
        pygame.draw.rect(card, fill, card.get_rect(), border_radius=10)
        ui.rich_text(card, message, 16, color, (14, 10), width - 28)
        t = 1.0 if tone == "yellow" else self.age / 0.3
        ui.popped(page, card, pygame.Rect(PAD, y, width, height), t)
        return y + height

    def draw_celebration(self, page: pygame.Surface, y: int, width: int, news: Passed, steps: list[StepResult]) -> int:
        """The big, happy card after a save made steps pass."""
        passed = steps[news.before : news.now]
        is_all = news.now == len(steps)
        if is_all:
            title = "You built the whole game!"
        elif len(passed) == 1:
            title = f"Step {news.before + 1} passed!"
        else:
            title = f"Steps {news.before + 1} to {news.now} passed!"
        inner = width - 32
        lines = [
            f"Your {step_names(passed)} {'works' if len(passed) == 1 else 'work'}. Every check passes.",
            f"**Try it in the game:** {passed[-1].step.try_it}",
        ]
        if not is_all:
            lines.append(f"**Then go on with step {news.now + 1} below.**")
        title_height = max(36, ui.text(pygame.Surface((1, 1)), title, 22, theme.TEXT, (0, 0), bold=True, wrap=inner - 46).height)
        height = 12 + title_height + sum(ui.rich_size(line, 16, inner)[1] + 6 for line in lines) + 4 + 14
        card = pygame.Surface((width, height), pygame.SRCALPHA)
        pygame.draw.rect(card, theme.GOOD_BACK, card.get_rect(), border_radius=14)
        pygame.draw.rect(card, theme.GOOD, card.get_rect(), width=2, border_radius=14)
        ui.round_mark(card, "check", (16 + 18, 12 + title_height / 2), 36, theme.GOOD)
        title_rect = ui.text(pygame.Surface((1, 1)), title, 22, theme.GOOD_TEXT, (0, 0), bold=True, wrap=inner - 46)
        ui.text(card, title, 22, theme.GOOD_TEXT, (16 + 46, 12 + (title_height - title_rect.height) // 2), bold=True, wrap=inner - 46)
        line_y = 12 + title_height + 8
        for line in lines:
            line_y = ui.rich_text(card, line, 16, theme.GOOD_TEXT, (16, line_y), inner).bottom + 6
        ui.popped(page, card, pygame.Rect(PAD, y, width, height), self.age / 0.45)
        return y + height

    def draw_confetti(self, page: pygame.Surface, origin: tuple[int, int]) -> None:
        """Bits of paper flying out from the check mark, once."""
        t = (self.age - 0.25) / 1.1
        if not 0 < t < 1:
            return
        reach = 88 * theme.ease_out(t)
        alpha = round(255 * min(1.0, (1 - t) / 0.3))
        for index in range(16):
            angle = math.radians(index * 22.5)
            piece = pygame.Surface((7, 11), pygame.SRCALPHA)
            pygame.draw.rect(piece, CONFETTI[index % 4], piece.get_rect(), border_radius=2)
            piece = pygame.transform.rotate(piece, -(index * 22.5 + 540 * theme.ease_out(t)))
            piece.set_alpha(alpha)
            center = (origin[0] + math.sin(angle) * reach, origin[1] - math.cos(angle) * reach)
            page.blit(piece, piece.get_rect(center=(round(center[0]), round(center[1]))))

    def draw_step(self, page: pygame.Surface, y: int, width: int, folder: str, current: StepResult, done: int) -> int:
        """The step to do now: what to do, the lessons that help, the checks and the hint."""
        y = ui.text(page, f"Step {done + 1}: {current.step.name}", 22, theme.TEXT, (PAD, y), bold=True, wrap=width).bottom + 8
        y = ui.text(page, current.step.goal, 16, theme.TEXT, (PAD, y), wrap=width).bottom + 10
        y = ui.text(page, "Open this file. It explains what to do. Write the function, then save:", 16, theme.TEXT, (PAD, y), wrap=width).bottom + 4
        y = ui.text(page, f"learn/{folder}/{current.step.file}", 15, theme.TEXT, (PAD, y), bold=True, mono=True, wrap=width).bottom + 18
        y = self.draw_chips(page, y, width, folder, current)

        checks = current.checks
        passed = sum(result.passed for result in checks)
        y = ui.text(page, "Checks", 17, theme.TEXT, (PAD, y), bold=True).bottom + 8
        y = ui.rich_text(page, f"**{passed} of {len(checks)}** pass. The step is done when they all do.", 16, theme.TEXT, (PAD, y), width).bottom + 6
        gap = 3
        for index, result in enumerate(checks):
            left = PAD + round(index * (width + gap) / len(checks))
            right = PAD + round((index + 1) * (width + gap) / len(checks)) - gap
            pygame.draw.rect(page, theme.GOOD if result.passed else theme.BAD_BAR, (left, y, right - left, 8), border_radius=4)
        y += 8 + 6
        if self.checked_at:
            y = ui.text(page, f"Checked your code at {self.checked_at}", 13, theme.MUTED, (PAD, y)).bottom
        y += 14

        first_failed = next((result for result in checks if not result.passed), None)
        for result in checks:
            text_height = ui.text(pygame.Surface((1, 1)), result.check.call, 14, theme.TEXT, (0, 0), mono=True, wrap=width - 34).height
            row = max(24, text_height)
            ui.round_mark(page, "check" if result.passed else "cross", (PAD + 12, y + row / 2), 24, theme.GOOD if result.passed else theme.BAD)
            ui.text(page, result.check.call, 14, theme.TEXT, (PAD + 34, y + (row - text_height) // 2), mono=True, wrap=width - 34)
            y += row + 8
            if result is first_failed:
                y = self.draw_failure(page, y, width, result) + 10

        y += 10
        label = "Hide the hint" if self.hint_open else "Show a hint"
        self.hint_rect = ui.text(page, label, 16, theme.ACCENT, (PAD, y), bold=True)
        y = self.hint_rect.bottom + 6
        if self.hint_open:
            y = ui.text(page, current.step.hint, 16, theme.TEXT, (PAD, y), wrap=width).bottom
        return y

    def draw_failure(self, page: pygame.Surface, y: int, width: int, result) -> int:
        """What the first failing check is about, what it should give and what it gave."""
        inside = width - 34 - 24
        body = pygame.Surface((inside, 1200), pygame.SRCALPHA)
        inner = 0
        rows = [*result.check.context, ("should be", result.check.expected), ("your result", result.got)]
        for label, value in rows:
            inner = ui.text(body, label, 13, theme.MUTED, (0, inner)).bottom + 2
            inner = ui.text(body, value, 14, theme.TEXT, (0, inner), mono=True, wrap=inside).bottom + 10
        if result.got == "None" and result.check.expected != "None":
            note = "Did the function forget to return its result?"
            inner = ui.text(body, note, 13, theme.MUTED, (0, inner - 4), wrap=inside).bottom + 10
        box = pygame.Rect(PAD + 34, y, width - 34, inner + 14)
        pygame.draw.rect(page, theme.PAGE, box, border_radius=10)
        page.blit(body, (box.x + 12, box.y + 12))
        return box.bottom

    def draw_chips(self, page: pygame.Surface, y: int, width: int, folder: str, current: StepResult) -> int:
        """A button for each lesson that helps with the step, in a dashed box."""
        lessons = lessons_for_step(folder, current.step.name, current.step.hint)
        if not lessons:
            return y
        done = self.lessons.done if self.lessons else set()
        inner = width - 28
        top = y
        intro = "**Useful here.** New to any of these? Each one has a short lesson and quiz, if you like."
        y = ui.rich_text(page, intro, 15, theme.TEXT, (PAD + 14, y + 10), inner).bottom + 8
        mouse = pygame.mouse.get_pos()
        spot = (mouse[0] - self.rect.x, mouse[1] - self.rect.y + self.scroll)
        x = PAD + 14
        for lesson in lessons:
            is_done = lesson.id in done
            chip_width = ui.text_size(lesson.label, 14, bold=True)[0] + 24 + (16 if is_done else 0)
            if x > PAD + 14 and x + chip_width > PAD + 14 + inner:
                x = PAD + 14
                y += 32 + 6
            chip = pygame.Rect(x, y, chip_width, 32)
            hovered = chip.collidepoint(spot) and self.rect.collidepoint(mouse)
            pygame.draw.rect(page, theme.CONTROL, chip, border_radius=16)
            edge = theme.ACCENT if hovered else theme.GOOD if is_done else theme.CONTROL_EDGE
            pygame.draw.rect(page, edge, chip, width=1, border_radius=16)
            label_x = chip.x + 12
            if is_done:
                ui.mark(page, "check", pygame.Rect(label_x, chip.centery - 6, 12, 12), theme.GOOD_TEXT, 0.16)
                label_x += 16
            ui.text(page, lesson.label, 14, theme.TEXT, (label_x, chip.centery), "midleft", bold=True)
            self.chips.append((chip, lesson.id))
            x = chip.right + 6
        bottom = y + 32 + 12
        ui.dashed_rect(page, theme.CONTROL_EDGE, pygame.Rect(PAD, top, width, bottom - top), radius=10)
        return bottom + 18

    def draw_all_lessons_link(self, page: pygame.Surface, y: int, width: int) -> int:
        links: list[tuple[int, pygame.Rect]] = []
        text = "[[Quizzes on the basics]] — list comprehensions, loops and more"
        bottom = ui.rich_text(page, text, 14, theme.MUTED, (PAD, y + 32), width, link_color=theme.ACCENT, links=links).bottom
        self.all_lessons = [rect for _, rect in links]
        return bottom

    def _finish(self, surface: pygame.Surface, page: pygame.Surface, bottom: int) -> None:
        self.content_height = bottom + PAD
        self.scroll = max(0, min(self.scroll, self.content_height - self.rect.height))
        surface.blit(page, self.rect, pygame.Rect(0, self.scroll, self.rect.width, self.rect.height))
        pygame.draw.line(surface, theme.CONTROL_EDGE, self.rect.topleft, self.rect.bottomleft)

    # The message over the game

    def draw_toast(self, surface: pygame.Surface, area: pygame.Rect, progress: Progress | None) -> None:
        """A short message about the last save at the top of area, over the
        game, so that it can't be missed. It goes away by itself."""
        if not self.toast_showing() or progress is None or self.news is None:
            self.toast_rect = pygame.Rect(0, 0, 0, 0)
            return
        tone, message = toast_message(self.news, progress)
        fill, color, strong = TONES[tone]
        if tone == "neutral":
            fill = theme.CONTROL
        text_width = ui.text_size(message, 18, bold=True)[0]
        rect = pygame.Rect(0, 0, 10 + 32 + 10 + text_width + 8 + 36, 48)
        rect.midtop = (area.centerx, area.y + 8)
        margin = 30
        image = pygame.Surface((rect.width + margin * 2, rect.height + margin * 2), pygame.SRCALPHA)
        inside = pygame.Rect(margin, margin, rect.width, rect.height)
        ui.shadow(image, inside, 24, offset=8, blur=20, alpha=40)
        pygame.draw.rect(image, fill, inside, border_radius=24)
        if tone == "good":
            pygame.draw.rect(image, strong, inside, width=2, border_radius=24)
        ui.round_mark(image, TOAST_MARKS[tone], (inside.x + 26, inside.centery), 32, strong)
        ui.text(image, message, 18, color, (inside.x + 52, inside.centery), "midleft", bold=True)
        ui.mark(image, "close", pygame.Rect(inside.right - 30, inside.centery - 7, 14, 14), theme.mix(fill, color, 0.7), 0.14)
        # It drops in, a little too far at first, and fades out at the end.
        drop = round(-24 * (1 - theme.ease_out_back(self.age / 0.35)))
        alpha = min(theme.ease_out(self.age / 0.35), (self.toast_time() - self.age) / 0.3)
        image.set_alpha(round(255 * max(0.0, min(alpha, 1.0))))
        surface.blit(image, (rect.x - margin, rect.y - margin + drop))
        self.toast_rect = rect
        self.toast_close_rect = pygame.Rect(rect.right - 44, rect.y, 44, rect.height)
