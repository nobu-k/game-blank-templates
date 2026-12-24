"""A box to write a few lines of code in, for the playground of a lesson."""

from __future__ import annotations

from typing import Callable

import pygame

from games.shared import theme, ui

SIZE = 15
PAD_X, PAD_Y = 16, 12
INDENT = "    "


class CodeBox:
    """An editable box of code. Click it to type: letters come as TEXTINPUT
    events; Backspace, Delete, Enter (which keeps the indent, and adds one
    after a colon), Tab, the arrows, Home and End work as usual, and
    Ctrl+Enter calls on_run. Place it by setting rect."""

    def __init__(self, text: str = "", on_run: Callable[[], None] | None = None) -> None:
        self.lines = [""]
        self.row = self.col = 0
        self.focused = False
        self.on_run = on_run
        self.rect = pygame.Rect(0, 0, 0, 0)
        self.text = text

    @property
    def text(self) -> str:
        return "\n".join(self.lines)

    @text.setter
    def text(self, text: str) -> None:
        self.lines = text.replace("\r\n", "\n").replace("\t", INDENT).split("\n")
        self.row = len(self.lines) - 1
        self.col = len(self.lines[-1])

    @staticmethod
    def line_height() -> int:
        return ui.font(SIZE, mono=True).get_linesize()

    def height(self) -> int:
        """How high the box is: its lines and one more, but at least 3."""
        return max(3, len(self.lines) + 1) * self.line_height() + PAD_Y * 2

    # Editing

    def insert(self, text: str) -> None:
        for index, part in enumerate(text.replace("\t", INDENT).split("\n")):
            if index:
                self.new_line(indent=False)
            line = self.lines[self.row]
            self.lines[self.row] = line[: self.col] + part + line[self.col :]
            self.col += len(part)

    def new_line(self, indent: bool = True) -> None:
        line = self.lines[self.row]
        before, after = line[: self.col], line[self.col :]
        spaces = len(before) - len(before.lstrip(" ")) if indent else 0
        if indent and before.rstrip().endswith(":"):
            spaces += len(INDENT)
        self.lines[self.row] = before
        self.lines.insert(self.row + 1, " " * spaces + after)
        self.row += 1
        self.col = spaces

    def backspace(self) -> None:
        if self.col > 0:
            line = self.lines[self.row]
            # In the spaces at the start of a line, take away a whole indent.
            count = 1
            if line[: self.col].strip() == "" and self.col % len(INDENT) == 0:
                count = len(INDENT)
            self.lines[self.row] = line[: self.col - count] + line[self.col :]
            self.col -= count
        elif self.row > 0:
            self.col = len(self.lines[self.row - 1])
            self.lines[self.row - 1] += self.lines.pop(self.row)
            self.row -= 1

    def delete(self) -> None:
        line = self.lines[self.row]
        if self.col < len(line):
            self.lines[self.row] = line[: self.col] + line[self.col + 1 :]
        elif self.row < len(self.lines) - 1:
            self.lines[self.row] += self.lines.pop(self.row + 1)

    def move(self, cols: int = 0, rows: int = 0) -> None:
        if rows:
            self.row = max(0, min(self.row + rows, len(self.lines) - 1))
            self.col = min(self.col, len(self.lines[self.row]))
        elif cols < 0 and self.col == 0 and self.row > 0:
            self.row -= 1
            self.col = len(self.lines[self.row])
        elif cols > 0 and self.col == len(self.lines[self.row]) and self.row < len(self.lines) - 1:
            self.row += 1
            self.col = 0
        else:
            self.col = max(0, min(self.col + cols, len(self.lines[self.row])))

    def place(self, pos: tuple[int, int]) -> None:
        """Puts the cursor where the mouse is."""
        mono = ui.font(SIZE, mono=True)
        self.row = max(0, min((pos[1] - self.rect.y - PAD_Y) // self.line_height(), len(self.lines) - 1))
        line = self.lines[self.row]
        x = pos[0] - self.rect.x - PAD_X
        self.col = min(range(len(line) + 1), key=lambda col: abs(mono.size(line[:col])[0] - x))

    def handle_event(self, event: pygame.event.Event) -> bool:
        """Returns True if the box used the event."""
        if event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            self.focused = self.rect.collidepoint(event.pos)
            if self.focused:
                self.place(event.pos)
            return self.focused
        if not self.focused:
            return False
        if event.type == pygame.TEXTINPUT:
            self.insert(event.text)
            return True
        if event.type != pygame.KEYDOWN:
            return False
        ctrl = event.mod & (pygame.KMOD_CTRL | pygame.KMOD_META)
        if event.key in (pygame.K_RETURN, pygame.K_KP_ENTER):
            if ctrl:
                if self.on_run:
                    self.on_run()
            else:
                self.new_line()
        elif event.key == pygame.K_BACKSPACE:
            self.backspace()
        elif event.key == pygame.K_DELETE:
            self.delete()
        elif event.key == pygame.K_TAB:
            self.insert(INDENT)
        elif event.key == pygame.K_LEFT:
            self.move(cols=-1)
        elif event.key == pygame.K_RIGHT:
            self.move(cols=1)
        elif event.key == pygame.K_UP:
            self.move(rows=-1)
        elif event.key == pygame.K_DOWN:
            self.move(rows=1)
        elif event.key == pygame.K_HOME:
            self.col = 0
        elif event.key == pygame.K_END:
            self.col = len(self.lines[self.row])
        else:
            # Letters come as TEXTINPUT; other keys do nothing here, but
            # mustn't reach the game either.
            return True
        return True

    def draw(self, surface: pygame.Surface) -> None:
        rect = self.rect
        pygame.draw.rect(surface, theme.PAGE, rect, border_radius=10)
        if self.focused:
            pygame.draw.rect(surface, theme.ACCENT, rect.inflate(4, 4), width=3, border_radius=12)
        else:
            pygame.draw.rect(surface, theme.CONTROL_EDGE, rect, width=1, border_radius=10)
        mono = ui.font(SIZE, mono=True)
        height = self.line_height()
        clip = surface.get_clip()
        inside = rect.inflate(-PAD_X, -4)
        surface.set_clip(inside.clip(clip))
        for index, line in enumerate(self.lines):
            if line:
                surface.blit(mono.render(line, True, theme.TEXT), (rect.x + PAD_X, rect.y + PAD_Y + index * height))
        if self.focused and pygame.time.get_ticks() % 1000 < 600:
            x = rect.x + PAD_X + mono.size(self.lines[self.row][: self.col])[0]
            y = rect.y + PAD_Y + self.row * height
            pygame.draw.line(surface, theme.TEXT, (x, y + 2), (x, y + height - 2), 2)
        surface.set_clip(clip)
