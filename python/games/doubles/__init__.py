import pygame

from games.shared import theme, ui
from games.shared.meta import GameMeta

# Two 2s about to become a 4, next to an 8: the game in one picture.
LIGHT_BLUE = (136, 185, 246)
LIGHT_GREEN = (135, 205, 169)
TILES = [(2, 0, 0, LIGHT_BLUE), (2, 1, 0, LIGHT_BLUE), (4, 0, 1, theme.BLUE), (8, 1, 1, LIGHT_GREEN)]


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    scale = rect.width / 64
    for value, x, y, fill in TILES:
        tile = pygame.Rect(
            rect.x + round((8 + x * 25) * scale),
            rect.y + round((8 + y * 25) * scale),
            round(23 * scale),
            round(23 * scale),
        )
        pygame.draw.rect(surface, fill, tile, border_radius=round(5 * scale))
        ui.text(surface, str(value), round(14 * scale), theme.TEXT, tile.center, "center", bold=True)


META = GameMeta(
    title="Doubles",
    blurb="Slide the tiles so that equal numbers meet and double. Can you make 1024?",
    order=90,
    draw_icon=draw_icon,
)
