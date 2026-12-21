import pygame

from games.shared import theme
from games.shared.meta import GameMeta


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    colors = [[theme.RED, theme.RED, theme.YELLOW], [theme.BLUE, theme.RED, theme.YELLOW], [theme.BLUE, theme.GREEN, theme.GREEN]]
    size = rect.width // 4
    for y, row in enumerate(colors):
        for x, color in enumerate(row):
            tile = pygame.Rect(rect.x + size // 2 + x * size, rect.y + size // 2 + y * size, size - 2, size - 2)
            pygame.draw.rect(surface, color, tile, border_radius=4)


META = GameMeta(
    title="SameGame",
    blurb="Remove groups of matching tiles. The bigger the group, the more points.",
    order=80,
    draw_icon=draw_icon,
)
