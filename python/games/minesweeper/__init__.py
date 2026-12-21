import pygame

from games.shared import theme, ui
from games.shared.meta import GameMeta

COVERED = (76, 106, 132)
REVEALED = (221, 229, 235)
FLAG_WHITE = (242, 245, 247)
NUMBER_COLORS = {"1": (31, 95, 209), "2": (29, 125, 58)}


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """A corner of a game: covered squares, numbers and a flag on a mine."""
    squares = [["", "", ""], ["flag", "2", ""], ["1", "1", ""]]
    k = rect.width / 64
    for y, row in enumerate(squares):
        for x, content in enumerate(row):
            left, top = rect.x + (8 + x * 16) * k, rect.y + (8 + y * 16) * k
            is_revealed = content not in ("", "flag")
            square = pygame.Rect(round(left), round(top), round(15 * k), round(15 * k))
            pygame.draw.rect(surface, REVEALED if is_revealed else COVERED, square, border_radius=round(3 * k))
            if is_revealed:
                ui.text(surface, content, round(11.5 * k), NUMBER_COLORS[content], square.center, "center", bold=True)
            elif content == "flag":
                pygame.draw.rect(surface, FLAG_WHITE, pygame.FRect(left + 5.6 * k, top + 2.5 * k, 1.8 * k, 9 * k))
                pygame.draw.rect(surface, FLAG_WHITE, pygame.FRect(left + 3 * k, top + 11 * k, 7.4 * k, 2 * k))
                pygame.draw.polygon(surface, theme.RED, [(left + 7.4 * k, top + 2.5 * k), (left + 12.8 * k, top + 5.5 * k), (left + 7.4 * k, top + 8.5 * k)])


META = GameMeta(
    title="Minesweeper",
    blurb="Find the hidden mines. Each number tells how many touch its square.",
    order=70,
    draw_icon=draw_icon,
)
