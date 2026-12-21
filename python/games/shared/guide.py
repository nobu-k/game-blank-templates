"""The panel beside the game in learning mode: the step to do now, and its checks."""

from __future__ import annotations

import pygame

from games.shared import theme, ui
from games.shared.checks import Progress

PAD = 24


class Guide:
    def __init__(self) -> None:
        self.scroll = 0
        self.content_height = 0
        self.hint_open = False
        self.hint_rect = pygame.Rect(0, 0, 0, 0)
        self.rect = pygame.Rect(0, 0, 0, 0)
        self.step_shown = -1

    def handle_event(self, event: pygame.event.Event) -> bool:
        if event.type == pygame.MOUSEWHEEL and self.rect.collidepoint(pygame.mouse.get_pos()):
            self.scroll = max(0, min(self.scroll - event.y * 40, self.content_height - self.rect.height))
            return True
        if event.type == pygame.MOUSEBUTTONDOWN and event.button == 1 and self.rect.collidepoint(event.pos):
            if self.hint_rect.collidepoint(event.pos[0], event.pos[1] + self.scroll - self.rect.y):
                self.hint_open = not self.hint_open
            return True
        return False

    def draw(
        self,
        surface: pygame.Surface,
        rect: pygame.Rect,
        folder: str,
        progress: Progress | None,
        error: str | None,
    ) -> None:
        self.rect = rect
        page = pygame.Surface((rect.width, 4000))
        page.fill(theme.CONTROL)
        width = rect.width - PAD * 2
        y = PAD

        if error or progress is None:
            y = ui.text(page, "Python can't run your code yet", 22, theme.TEXT, (PAD, y), bold=True, wrap=width).bottom + 10
            y = ui.text(page, error or "", 14, theme.FAIL, (PAD, y), mono=True, wrap=width).bottom + 10
            y = ui.text(page, "Fix it and save: the game starts again by itself.", 16, theme.TEXT, (PAD, y), wrap=width).bottom
            self._finish(surface, page, y)
            return

        steps = progress.steps
        done = progress.finished
        if done != self.step_shown:
            self.step_shown, self.hint_open, self.scroll = done, False, 0

        gap = 4
        size = min(26, (width - gap * (len(steps) - 1)) // len(steps))
        for index in range(len(steps)):
            box = pygame.Rect(PAD + index * (size + gap), y, size, size)
            if index < done:
                pygame.draw.rect(page, theme.YELLOW, box, border_radius=6)
            else:
                pygame.draw.rect(page, theme.CONTROL_EDGE, box, width=1, border_radius=6)
        y += size + 8
        y = ui.text(page, f"{done} of {len(steps)} steps done", 14, theme.MUTED, (PAD, y)).bottom + 16

        if done > 0:
            finished = steps[done - 1].step
            note = pygame.Rect(PAD, y, width, 0)
            body = pygame.Surface((width - 28, 400), pygame.SRCALPHA)
            inner = ui.text(body, f"{finished.name} works!", 16, theme.NOTE_TEXT, (0, 0), bold=True, wrap=width - 28).bottom + 2
            inner = ui.text(body, finished.try_it, 16, theme.NOTE_TEXT, (0, inner), wrap=width - 28).bottom
            note.height = inner + 24
            pygame.draw.rect(page, theme.NOTE, note, border_radius=10)
            page.blit(body, (PAD + 14, y + 12))
            y = note.bottom + 22

        if done == len(steps):
            y = ui.text(page, "You built it!", 24, theme.TEXT, (PAD, y), bold=True).bottom + 8
            y = ui.text(page, "The rules of this game now run on your code. Go back to all games and pick the next one.", 16, theme.TEXT, (PAD, y), wrap=width).bottom
            self._finish(surface, page, y)
            return

        current = steps[done]
        y = ui.text(page, f"Step {done + 1}: {current.step.name}", 22, theme.TEXT, (PAD, y), bold=True, wrap=width).bottom + 8
        y = ui.text(page, current.step.goal, 16, theme.TEXT, (PAD, y), wrap=width).bottom + 10
        y = ui.text(page, "Open this file. It explains what to do. Write the function, then save:", 16, theme.TEXT, (PAD, y), wrap=width).bottom + 4
        y = ui.text(page, f"learn/{folder}/{current.step.file}", 15, theme.TEXT, (PAD, y), bold=True, mono=True, wrap=width).bottom + 18

        y = ui.text(page, "Checks", 17, theme.TEXT, (PAD, y), bold=True).bottom + 8
        first_failed = next((result for result in current.checks if not result.passed), None)
        for result in current.checks:
            mark = "Pass" if result.passed else "Fail"
            ui.text(page, mark, 14, theme.PASS if result.passed else theme.FAIL, (PAD, y + 1), bold=True)
            y = ui.text(page, result.check.call, 14, theme.TEXT, (PAD + 46, y), mono=True, wrap=width - 46).bottom + 8
            if result is first_failed:
                box_top = y
                body = pygame.Surface((width - 46 - 24, 1200), pygame.SRCALPHA)
                inner = 0
                rows = [*result.check.context, ("should be", result.check.expected), ("your result", result.got)]
                for label, value in rows:
                    inner = ui.text(body, label, 13, theme.MUTED, (0, inner)).bottom + 2
                    inner = ui.text(body, value, 14, theme.TEXT, (0, inner), mono=True, wrap=width - 46 - 24).bottom + 10
                if result.got == "None" and result.check.expected != "None":
                    note = "Did the function forget to return its result?"
                    inner = ui.text(body, note, 13, theme.MUTED, (0, inner - 4), wrap=width - 46 - 24).bottom + 10
                box = pygame.Rect(PAD + 46, box_top, width - 46, inner + 14)
                pygame.draw.rect(page, theme.PAGE, box, border_radius=10)
                page.blit(body, (box.x + 12, box.y + 12))
                y = box.bottom + 10

        y += 10
        label = "Hide the hint" if self.hint_open else "Show a hint"
        self.hint_rect = ui.text(page, label, 16, theme.ACCENT, (PAD, y), bold=True)
        y = self.hint_rect.bottom + 6
        if self.hint_open:
            y = ui.text(page, current.step.hint, 16, theme.TEXT, (PAD, y), wrap=width).bottom
        self._finish(surface, page, y)

    def _finish(self, surface: pygame.Surface, page: pygame.Surface, bottom: int) -> None:
        self.content_height = bottom + PAD
        self.scroll = max(0, min(self.scroll, self.content_height - self.rect.height))
        surface.blit(page, self.rect, pygame.Rect(0, self.scroll, self.rect.width, self.rect.height))
        pygame.draw.line(surface, theme.CONTROL_EDGE, self.rect.topleft, self.rect.bottomleft)
