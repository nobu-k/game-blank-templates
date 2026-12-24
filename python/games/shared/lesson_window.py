"""The window with the lessons, drawn over everything: the list of them all,
or one lesson with its explanation, a playground to try code in, and a quiz.
It scrolls with the mouse wheel, and closes with Esc, its close button or a
click on the dark backdrop around it."""

from __future__ import annotations

import functools
from typing import Callable

import pygame

from games.shared import storage, theme, ui
from games.shared.codebox import CodeBox
from games.shared.lessons import LESSONS, CodeQuestion, Lesson, Question
from games.shared.playground import CRASH, Running

#: The ids of the lessons whose every question was answered, in storage.
DONE_KEY = "lessons.done"
WIDTH = 736
PAD = 24
LESSON_BY_ID = {lesson.id: lesson for lesson in LESSONS}


@functools.cache
def italic(size: int) -> pygame.font.Font:
    each = pygame.font.SysFont(ui.SANS, size)
    each.italic = True
    return each


def mixed_up(count: int, seed: str) -> list[int]:
    """The numbers 0 to count - 1 in a mixed-up order, always the same for a
    seed, so that the right answer isn't always the first one."""
    hash_ = 7
    for char in seed:
        hash_ = (hash_ * 31 + ord(char)) % 2**32
    order = list(range(count))
    for i in range(count - 1, 0, -1):
        hash_ = (hash_ * 1103515245 + 12345) % 2**32
        j = hash_ % (i + 1)
        order[i], order[j] = order[j], order[i]
    return order


def done_badge_width() -> int:
    return 22 + ui.text_size("Done", 13, bold=True)[0] + 10


def done_badge(surface: pygame.Surface, left: int, middle: int) -> pygame.Rect:
    """A small green "✓ Done". Returns where it went."""
    rect = pygame.Rect(left, middle - 11, done_badge_width(), 22)
    pygame.draw.rect(surface, theme.GOOD_BACK, rect, border_radius=11)
    ui.mark(surface, "check", pygame.Rect(rect.x + 8, rect.y + 5, 12, 12), theme.GOOD_TEXT, 0.16)
    ui.text(surface, "Done", 13, theme.GOOD_TEXT, (rect.x + 23, rect.centery), "midleft", bold=True)
    return rect


def wrapped(string: str, size: int, width: int) -> list[str]:
    """The lines bold text breaks into at width."""
    lines = [""]
    for word in string.split(" "):
        attempt = f"{lines[-1]} {word}".strip()
        if lines[-1] and ui.text_size(attempt, size, bold=True)[0] > width:
            lines.append(word)
        else:
            lines[-1] = attempt
    return lines


class LessonWindow:
    def __init__(self) -> None:
        #: None while closed, "all" for the list, or the id of a lesson.
        self.view: str | None = None
        stored = storage.load(DONE_KEY, [])
        self.done: set[str] = {each for each in stored if isinstance(each, str)} if isinstance(stored, list) else set()
        self.scroll = 0
        self.content_height = 0
        #: Where the window was in the last frame, and what could be clicked.
        self.rect = pygame.Rect(0, 0, 0, 0)
        self.targets: list[tuple[pygame.Rect, Callable[[], None]]] = []
        self.code = CodeBox(on_run=self.run_code)
        self.running: Running | None = None
        #: For each question, the choices picked so far, in order.
        self.picked: list[list[int]] = []
        #: Where the playground starts, from the top of the window's content.
        self.playground_top = 0

    @property
    def is_open(self) -> bool:
        return self.view is not None

    @property
    def lesson(self) -> Lesson | None:
        return LESSON_BY_ID.get(self.view or "")

    def open_all(self) -> None:
        self.view = "all"
        self.scroll = 0
        self.code.focused = False

    def open_lesson(self, lesson_id: str) -> None:
        lesson = LESSON_BY_ID.get(lesson_id)
        if lesson is None:
            return
        self.view = lesson_id
        self.scroll = 0
        self.code.text = lesson.example
        self.code.focused = False
        self.picked = [[] for _ in lesson.questions]
        self.run_code()

    def close(self) -> None:
        self.view = None
        self.code.focused = False

    def run_code(self) -> None:
        self.running = Running(self.code.text)

    def try_code(self, code: str) -> None:
        """Puts code in the playground, runs it, and scrolls up to it."""
        self.code.text = code
        self.run_code()
        self.scroll = max(0, self.playground_top - 60)

    def choose(self, question: int, choice: int) -> None:
        picked = self.picked[question]
        if choice in picked or 0 in picked:
            return
        picked.append(choice)
        lesson = self.lesson
        if lesson and all(0 in each for each in self.picked) and lesson.id not in self.done:
            self.done.add(lesson.id)
            storage.save(DONE_KEY, sorted(self.done))

    # Events

    def handle_event(self, event: pygame.event.Event) -> bool:
        """While open, the window takes every event, so none reaches the game."""
        if not self.is_open:
            return False
        if event.type == pygame.KEYDOWN and event.key == pygame.K_ESCAPE:
            self.close()
        elif event.type == pygame.MOUSEWHEEL:
            self.scroll_by(-event.y * 40)
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            if not self.rect.collidepoint(event.pos):
                self.close()
            elif not self.code.handle_event(event):
                for rect, action in reversed(self.targets):
                    if rect.collidepoint(event.pos):
                        action()
                        break
        elif self.code.handle_event(event):
            pass
        elif event.type == pygame.KEYDOWN:
            steps = {pygame.K_UP: -40, pygame.K_DOWN: 40, pygame.K_PAGEUP: 60 - self.rect.height, pygame.K_PAGEDOWN: self.rect.height - 60}
            if event.key in steps:
                self.scroll_by(steps[event.key])
            elif event.key == pygame.K_HOME:
                self.scroll = 0
            elif event.key == pygame.K_END:
                self.scroll_by(self.content_height)
        return True

    def scroll_by(self, amount: int) -> None:
        self.scroll = max(0, min(self.scroll + amount, self.content_height - self.rect.height))

    # Drawing

    def draw(self, surface: pygame.Surface) -> None:
        if not self.is_open:
            return
        width, height = surface.get_size()
        backdrop = pygame.Surface((width, height), pygame.SRCALPHA)
        backdrop.fill((*theme.BACKDROP, theme.BACKDROP_ALPHA))
        surface.blit(backdrop, (0, 0))
        window_width = min(WIDTH, width - 24)
        window_height = min(self.content_height or height, height - 24)
        self.rect = pygame.Rect((width - window_width) // 2, (height - window_height) // 2, window_width, window_height)
        ui.shadow(surface, self.rect, 16, offset=20, blur=30, alpha=80)
        pygame.draw.rect(surface, theme.CONTROL, self.rect, border_radius=16)
        clip = surface.get_clip()
        surface.set_clip(self.rect.inflate(0, -4).clip(clip))
        self.targets = []
        top = self.rect.y - self.scroll
        lesson = self.lesson
        bottom = self.draw_lesson(surface, lesson, top) if lesson else self.draw_all(surface, top)
        self.content_height = bottom - top + PAD
        self.scroll = max(0, min(self.scroll, self.content_height - self.rect.height))
        surface.set_clip(clip)
        self.draw_scrollbar(surface)

    def target(self, rect: pygame.Rect, action: Callable[[], None]) -> None:
        """Makes rect clickable, as far as it shows in the window."""
        visible = rect.clip(self.rect)
        if visible.width and visible.height:
            self.targets.append((visible, action))

    def button(self, surface: pygame.Surface, label: str, x: int, y: int, action: Callable[[], None], primary: bool = False) -> pygame.Rect:
        button = ui.Button(label, action, primary=primary)
        button.rect = pygame.Rect(x, y, button.width(), 40)
        button.draw(surface)
        self.target(button.rect, action)
        return button.rect

    def link(self, surface: pygame.Surface, label: str, pos: tuple[int, int], action: Callable[[], None]) -> pygame.Rect:
        links: list[tuple[int, pygame.Rect]] = []
        rect = ui.rich_text(surface, f"[[{label}]]", 16, theme.ACCENT, pos, links=links)
        for _, each in links:
            self.target(each, action)
        return rect

    def close_button(self, surface: pygame.Surface, y: int) -> None:
        rect = pygame.Rect(self.rect.right - PAD - 32, y, 40, 40)
        if rect.collidepoint(pygame.mouse.get_pos()):
            pygame.draw.rect(surface, theme.PAGE, rect, border_radius=10)
        ui.mark(surface, "close", rect.inflate(-24, -24), theme.TEXT, 0.14)
        self.target(rect, self.close)

    def heading(self, surface: pygame.Surface, string: str, y: int, size: int = 18) -> int:
        return ui.text(surface, string, size, theme.TEXT, (self.rect.x + PAD, y), bold=True, wrap=self.rect.width - PAD * 2).bottom

    def draw_all(self, surface: pygame.Surface, top: int) -> int:
        left, inner = self.rect.x + PAD, self.rect.width - PAD * 2
        self.close_button(surface, top + 16)
        y = self.heading(surface, "Quizzes on the basics", top + 60, 26) + 8
        intro = (
            "Short lessons on the parts of Python that the steps use, each with a quiz. "
            "They are all optional: take any of them, in any order, whenever you like."
        )
        y = ui.rich_text(surface, intro, 16, theme.TEXT, (left, y), inner).bottom + 6
        done = len(self.done & LESSON_BY_ID.keys())
        y = ui.text(surface, f"{done} of {len(LESSONS)} done", 16, theme.MUTED, (left, y)).bottom
        columns = 2 if inner >= 2 * 300 + 8 else 1
        card_width = (inner - 8 * (columns - 1)) // columns
        line_height = ui.font(16, True).get_linesize()
        mouse = pygame.mouse.get_pos()
        for group in dict.fromkeys(lesson.group for lesson in LESSONS):
            y = self.heading(surface, group, y + 26) + 10
            lessons = [lesson for lesson in LESSONS if lesson.group == group]
            for start in range(0, len(lessons), columns):
                row = lessons[start : start + columns]

                def title_lines(lesson: Lesson) -> list[str]:
                    badge = done_badge_width() + 8 if lesson.id in self.done else 0
                    return wrapped(lesson.title, 16, card_width - 28 - badge)

                height = max(52, max(len(title_lines(lesson)) for lesson in row) * line_height + 22)
                for index, lesson in enumerate(row):
                    rect = pygame.Rect(left + index * (card_width + 8), y, card_width, height)
                    hovered = rect.collidepoint(mouse) and self.rect.collidepoint(mouse)
                    pygame.draw.rect(surface, theme.CONTROL, rect, border_radius=10)
                    pygame.draw.rect(surface, theme.ACCENT if hovered else theme.CONTROL_EDGE, rect, width=1, border_radius=10)
                    lines = title_lines(lesson)
                    for number, line in enumerate(lines):
                        middle = rect.centery + (number - (len(lines) - 1) / 2) * line_height
                        ui.text(surface, line, 16, theme.TEXT, (rect.x + 14, round(middle)), "midleft", bold=True)
                    if lesson.id in self.done:
                        done_badge(surface, rect.right - 14 - done_badge_width(), rect.centery)
                    self.target(rect, lambda lesson=lesson: self.open_lesson(lesson.id))
                y += height + 8
            y -= 8
        return y

    def draw_lesson(self, surface: pygame.Surface, lesson: Lesson, top: int) -> int:
        left, inner = self.rect.x + PAD, self.rect.width - PAD * 2
        self.link(surface, "‹ All quizzes", (left, top + 24), self.open_all)
        self.close_button(surface, top + 16)
        y = top + 64
        x = left
        for letter in lesson.group.upper():
            x = ui.text(surface, letter, 14, theme.MUTED, (x, y), bold=True).right + 1
        y += 24
        is_done = lesson.id in self.done
        title_width = ui.text_size(lesson.title, 26, bold=True)[0]
        title = ui.text(surface, lesson.title, 26, theme.TEXT, (left, y), bold=True, wrap=inner)
        if is_done and title_width + 12 + done_badge_width() <= inner:
            done_badge(surface, title.right + 12, title.centery)
        elif is_done:
            title.height += done_badge(surface, left, title.bottom + 15).bottom - title.bottom
        y = title.bottom + 8
        before = [LESSON_BY_ID[each] for each in lesson.before if each in LESSON_BY_ID]
        if before:
            names = " and ".join(f"[[{each.label}]]" for each in before)
            links: list[tuple[int, pygame.Rect]] = []
            y = ui.rich_text(surface, f"It helps to know {names} first.", 16, theme.TEXT, (left, y), inner, link_color=theme.ACCENT, links=links).bottom + 8
            for index, rect in links:
                self.target(rect, lambda each=before[index]: self.open_lesson(each.id))
        for paragraph in lesson.explain:
            y = ui.rich_text(surface, paragraph, 16, theme.TEXT, (left, y), inner).bottom + 8
        y = self.draw_playground(surface, y + 20)
        y = self.draw_quiz(surface, lesson, y + 28)
        x = self.button(surface, "Close", left, y + 24, self.close, primary=True).right + 8
        return self.button(surface, "More quizzes", x, y + 24, self.open_all).bottom

    def draw_playground(self, surface: pygame.Surface, y: int) -> int:
        left, inner = self.rect.x + PAD, self.rect.width - PAD * 2
        self.playground_top = y - (self.rect.y - self.scroll)
        y = self.heading(surface, "Try it", y) + 6
        hint = "Change the code and press Run. You see the value of the last line, and whatever `print()` prints."
        y = ui.rich_text(surface, hint, 16, theme.MUTED, (left, y), inner).bottom + 8
        self.code.rect = pygame.Rect(left, y, inner, self.code.height())
        self.code.draw(surface)
        run = self.button(surface, "Run", left, self.code.rect.bottom + 8, self.run_code, primary=True)
        ui.text(surface, "or Ctrl+Enter", 16, theme.MUTED, (run.right + 12, run.centery), "midleft")
        return self.draw_outcome(surface, run.bottom + 8)

    def draw_outcome(self, surface: pygame.Surface, y: int) -> int:
        """What the playground's code gave, in a box under it."""
        left, inner = self.rect.x + PAD, self.rect.width - PAD * 2
        label_width = 72
        outcome = self.running.outcome if self.running else None
        rows: list[tuple[str, str, pygame.font.Font, tuple]] = []
        if outcome is None:
            rows.append(("", "Running…", ui.font(16), theme.MUTED))
        else:
            if outcome.printed:
                rows.append(("printed", "\n".join(outcome.printed), ui.font(15, mono=True), theme.TEXT))
            if outcome.error is not None:
                rows.append(("error", outcome.error, ui.font(16), theme.BAD_TEXT))
            elif outcome.value is not None:
                rows.append(("gives", outcome.value, ui.font(15, mono=True), theme.TEXT))
            elif not outcome.printed:
                nothing = "Nothing to show: nothing was printed, and the last line isn't a value (such as x = 1, or a loop)."
                rows.append(("", nothing, ui.font(16), theme.MUTED))
        images = []
        for label, string, each, color in rows:
            width = inner - 32 - (label_width if label else 0)
            images.append((label, [each.render(line or " ", True, color, None, width) for line in string.split("\n")]))
        height = sum(image.get_height() for _, lines in images for image in lines) + 6 * (len(images) - 1)
        box = pygame.Rect(left, y, inner, max(44, height + 20))
        pygame.draw.rect(surface, theme.CONTROL_EDGE, box, width=2, border_radius=10)
        line_y = box.centery - height // 2
        for label, lines in images:
            if label:
                ui.text(surface, label, 13, theme.MUTED, (box.x + 16, line_y + 2))
            for image in lines:
                surface.blit(image, (box.x + 16 + (label_width if label else 0), line_y))
                line_y += image.get_height()
            line_y += 6
        return box.bottom

    def draw_quiz(self, surface: pygame.Surface, lesson: Lesson, y: int) -> int:
        left, inner = self.rect.x + PAD, self.rect.width - PAD * 2
        y = self.heading(surface, "Quiz", y) + 6
        y = ui.text(surface, "Pick an answer. Not sure? Guess, or try the code above first.", 16, theme.MUTED, (left, y), wrap=inner).bottom + 16
        for index, question in enumerate(lesson.questions):
            ui.text(surface, f"{index + 1}.", 16, theme.TEXT, (left, y), bold=True)
            y = self.draw_question(surface, index, question, y) + 24
        right = sum(0 in each for each in self.picked)
        total = len(lesson.questions)
        score = "All right! You know this one now." if right == total else f"{right} of {total} answered"
        return ui.text(surface, score, 16, theme.GOOD_TEXT if right == total else theme.TEXT, (left, y - 4), bold=True).bottom

    def draw_question(self, surface: pygame.Surface, index: int, question: Question, y: int) -> int:
        left, inner = self.rect.x + PAD + 26, self.rect.width - PAD * 2 - 26
        is_code = isinstance(question, CodeQuestion)
        if isinstance(question, CodeQuestion):
            y = ui.text(surface, "What does this give?", 16, theme.TEXT, (left, y), bold=True).bottom + 8
            lines = question.code.split("\n")
            line_height = ui.font(15, mono=True).get_linesize()
            block = pygame.Rect(left, y, inner, len(lines) * line_height + 24)
            pygame.draw.rect(surface, theme.PAGE, block, border_radius=10)
            for number, line in enumerate(lines):
                ui.text(surface, line, 15, theme.TEXT, (block.x + 16, block.y + 12 + number * line_height), mono=True)
            y = block.bottom + 10
        else:
            y = ui.rich_text(surface, f"Which one gives `{question.target}`?", 16, theme.TEXT, (left, y), inner, bold=True).bottom + 8
        picked = self.picked[index] if index < len(self.picked) else []
        is_right = 0 in picked
        order = mixed_up(len(question.choices), ",".join(question.choices))
        # All in a row if they fit, or else one under another.
        needed = max(160, max(self.choice_size(choice, 10_000)[0] for choice in question.choices) + 28 + 22)
        count = len(question.choices)
        columns = count if is_code and needed * count + 8 * (count - 1) <= inner else 1
        choice_width = (inner - 8 * (columns - 1)) // columns
        text_width = choice_width - 28 - 22
        mouse = pygame.mouse.get_pos()
        for start in range(0, len(order), columns):
            row = order[start : start + columns]
            height = max(44, max(self.choice_size(question.choices[choice], text_width)[1] + 16 for choice in row))
            for column, choice in enumerate(row):
                rect = pygame.Rect(left + column * (choice_width + 8), y, choice_width, height)
                was_picked = choice in picked
                enabled = not is_right and not was_picked
                if was_picked:
                    fill, edge, ink = (theme.GOOD_BACK, theme.GOOD, theme.GOOD_TEXT) if choice == 0 else (theme.BAD_BACK, theme.BAD, theme.BAD_TEXT)
                    pygame.draw.rect(surface, fill, rect, border_radius=10)
                    pygame.draw.rect(surface, edge, rect, width=2, border_radius=10)
                    ui.mark(surface, "check" if choice == 0 else "cross", pygame.Rect(rect.x + 12, rect.centery - 7, 14, 14), ink, 0.17)
                    color = theme.TEXT
                else:
                    hovered = enabled and rect.collidepoint(mouse) and self.rect.collidepoint(mouse)
                    edge = theme.ACCENT if hovered else theme.CONTROL_EDGE
                    pygame.draw.rect(surface, theme.CONTROL, rect, border_radius=10)
                    pygame.draw.rect(surface, edge if enabled else theme.mix(theme.CONTROL, edge, 0.5), rect, width=1, border_radius=10)
                    color = theme.TEXT if enabled else theme.mix(theme.CONTROL, theme.TEXT, 0.45)
                self.draw_choice(surface, question.choices[choice], rect.x + 14 + (22 if was_picked else 0), rect.centery, text_width, color)
                if enabled:
                    self.target(rect, lambda index=index, choice=choice: self.choose(index, choice))
            y += height + 8
        if is_right:
            return self.note(surface, f"**Right!** {question.why}", left, y + 2, inner, theme.GOOD_TEXT, theme.GOOD_BACK)
        if picked and isinstance(question, CodeQuestion):
            message = "**Not quite.** Try another answer, or [[run this code in the playground]] to see."
            return self.note(surface, message, left, y + 2, inner, theme.BAD_TEXT, theme.BAD_BACK, lambda: self.try_code(question.code))
        if picked:
            return self.note(surface, "**Not quite.** Try another answer.", left, y + 2, inner, theme.BAD_TEXT, theme.BAD_BACK)
        return y - 8

    @staticmethod
    def choice_size(string: str, width: int) -> tuple[int, int]:
        if string == CRASH:
            return italic(15).size("it crashes with an error")
        return ui.text(pygame.Surface((1, 1)), string, 15, theme.TEXT, (0, 0), bold=True, mono=True, wrap=width).size

    @staticmethod
    def draw_choice(surface: pygame.Surface, string: str, x: int, middle: int, width: int, color) -> None:
        if string == CRASH:
            image = italic(15).render("it crashes with an error", True, color)
            surface.blit(image, image.get_rect(midleft=(x, middle)))
        else:
            ui.text(surface, string, 15, color, (x, middle), "midleft", bold=True, mono=True, wrap=width)

    def note(self, surface: pygame.Surface, message: str, left: int, y: int, width: int, color, fill, action: Callable[[], None] | None = None) -> int:
        """A short message on a colored background, such as "Right!". Its
        [[link]], if it has one, runs action. Returns its bottom."""
        box = pygame.Rect(left, y, width, ui.rich_size(message, 16, width - 24)[1] + 12)
        pygame.draw.rect(surface, fill, box, border_radius=8)
        links: list[tuple[int, pygame.Rect]] = []
        ui.rich_text(surface, message, 16, color, (box.x + 12, box.y + 6), width - 24, links=links)
        for _, rect in links:
            if action:
                self.target(rect, action)
        return box.bottom

    def draw_scrollbar(self, surface: pygame.Surface) -> None:
        if self.content_height <= self.rect.height:
            return
        track = self.rect.height - 32
        thumb = max(40, track * self.rect.height // self.content_height)
        reach = self.content_height - self.rect.height
        y = self.rect.y + 16 + (track - thumb) * self.scroll // max(1, reach)
        pygame.draw.rect(surface, theme.CONTROL_EDGE, (self.rect.right - 9, y, 5, thumb), border_radius=3)
