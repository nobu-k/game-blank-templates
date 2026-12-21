import pygame

from games.shared import theme, ui
from games.shared.meta import GameMeta


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """The last move of an 8 Puzzle: tile 8 is about to slide into the gap."""
    scale = rect.width / 64
    rows = [(theme.RED, [1, 2, 3]), (theme.YELLOW, [4, 5, 6]), (theme.BLUE, [7, 0, 8])]
    for y, (color, tiles) in enumerate(rows):
        for x, tile in enumerate(tiles):
            box = pygame.Rect(
                rect.x + round((8 + x * 16) * scale),
                rect.y + round((8 + y * 16) * scale),
                round(15 * scale),
                round(15 * scale),
            )
            pygame.draw.rect(surface, theme.BOARD_LINE if tile == 0 else color, box, border_radius=round(3.5 * scale))
            if tile:
                ui.text(surface, str(tile), round(10 * scale), theme.TEXT, box.center, "center", bold=True)


META = GameMeta(
    title="15 Puzzle",
    blurb="Slide the numbered tiles back into order, using the one empty space.",
    order=40,
    draw_icon=draw_icon,
)
