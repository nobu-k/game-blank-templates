import pygame

from games.shared import theme, ui
from games.shared.meta import GameMeta

# A small puzzle, solved: numbers on top and on the left, filled squares, and
# crosses on the two squares that stay empty. On the web version's 64 × 64 grid.
PICTURE = [".##", "###", "##."]
ROW_CLUES = ["2", "3", "2"]
COLUMN_CLUES = ["2", "3", "2"]
ORIGIN = 21
STEP = 13
EMPTY = (34, 55, 74)
CROSS = (138, 162, 181)


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    k = rect.width / 64

    def at(x: float, y: float) -> tuple[int, int]:
        return round(rect.x + x * k), round(rect.y + y * k)

    size = round(10 * k)
    # The web version puts each number's baseline at y; its middle is a little higher.
    for x, clue in enumerate(COLUMN_CLUES):
        ui.text(surface, clue, size, theme.WHITE_PIECE, at(ORIGIN + x * STEP + 6, ORIGIN - 5 - 3.6), "center", bold=True)
    for y, clue in enumerate(ROW_CLUES):
        ui.text(surface, clue, size, theme.WHITE_PIECE, at(ORIGIN - 7, ORIGIN + y * STEP + 9.5 - 3.6), "center", bold=True)
    for y, line in enumerate(PICTURE):
        for x, symbol in enumerate(line):
            left, top = ORIGIN + x * STEP, ORIGIN + y * STEP
            square = pygame.Rect(*at(left, top), round(12 * k), round(12 * k))
            if symbol == "#":
                pygame.draw.rect(surface, theme.GREEN, square, border_radius=round(2 * k))
            else:
                pygame.draw.rect(surface, EMPTY, square, border_radius=round(2 * k))
                width = max(1, round(1.6 * k))
                pygame.draw.line(surface, CROSS, at(left + 3.5, top + 3.5), at(left + 8.5, top + 8.5), width)
                pygame.draw.line(surface, CROSS, at(left + 8.5, top + 3.5), at(left + 3.5, top + 8.5), width)


META = GameMeta(
    title="Nonogram",
    blurb="Fill in squares so each row and column matches its numbers, and a picture appears.",
    order=135,
    draw_icon=draw_icon,
)
