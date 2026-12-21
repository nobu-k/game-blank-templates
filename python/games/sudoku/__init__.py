import pygame

from games.shared import theme, ui
from games.shared.meta import GameMeta

#: One box of a grid being filled in: digits from the puzzle in white, the
#: player's own in blue, and the selected cell in yellow.
CELLS = [("4", "given"), ("", ""), ("7", "given"), ("", ""), ("2", "selected"), ("9", "entered"), ("8", "given"), ("1", "entered"), ("", "")]


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    k = rect.width / 64
    for index, (digit, kind) in enumerate(CELLS):
        left, top = rect.x + (8 + index % 3 * 16) * k, rect.y + (8 + index // 3 * 16) * k
        square = pygame.Rect(round(left), round(top), round(15 * k), round(15 * k))
        pygame.draw.rect(surface, theme.YELLOW if kind == "selected" else theme.BOARD_LINE, square, border_radius=round(3 * k))
        if digit:
            color = {"given": theme.WHITE, "entered": theme.BLUE, "selected": theme.BOARD}[kind]
            ui.text(surface, digit, round(11.5 * k), color, square.center, "center", bold=True)


META = GameMeta(
    title="Sudoku",
    blurb="Fill the grid so that every row, column and box holds the digits 1 to 9 once.",
    order=130,
    draw_icon=draw_icon,
)
