import pygame

from games.shared import theme
from games.shared.meta import GameMeta

#: A plus of lights that are on, as one press leaves it on a dark board.
ICON = [[False, True, False], [True, True, True], [False, True, False]]


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    scale = rect.width / 64
    for y, row in enumerate(ICON):
        for x, lit in enumerate(row):
            light = pygame.Rect(rect.x + (8 + x * 16) * scale, rect.y + (8 + y * 16) * scale, 15 * scale, 15 * scale)
            pygame.draw.rect(surface, theme.YELLOW if lit else theme.BOARD_LINE, light, border_radius=round(3.5 * scale))
            center = (light.x + 7.5 * scale, light.y + 7.5 * scale)
            if lit:
                pygame.draw.aacircle(surface, (255, 251, 234), center, 3.25 * scale)
            else:
                pygame.draw.aacircle(surface, (95, 122, 143), center, 3.25 * scale, max(1, round(1.5 * scale)))


META = GameMeta(
    title="Lights Out",
    blurb="Pressing a light switches it and its neighbors. Switch them all off.",
    order=10,
    draw_icon=draw_icon,
)
