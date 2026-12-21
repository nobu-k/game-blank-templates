import pygame

from games.bricks.app import CHALK
from games.shared import theme
from games.shared.meta import GameMeta

#: Three rows of the wall, by color, with two bricks already broken.
ICON_ROWS = [
    [theme.RED, theme.RED, theme.RED, theme.RED],
    [theme.YELLOW, None, theme.YELLOW, theme.YELLOW],
    [theme.BLUE, theme.BLUE, None, theme.BLUE],
]


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """The web version's icon, in a 64 by 64 box: the wall, the ball on its way, and the paddle."""
    scale = 4
    unit = rect.width * scale / 64
    canvas = pygame.Surface((rect.width * scale, rect.height * scale), pygame.SRCALPHA)
    for y, row in enumerate(ICON_ROWS):
        for x, color in enumerate(row):
            if color:
                brick = pygame.Rect(round((5 + x * 14) * unit), round((9 + y * 8.5) * unit), round(12 * unit), round(6.5 * unit))
                pygame.draw.rect(canvas, color, brick, border_radius=round(1.6 * unit))
    # The dotted line the ball came along
    dot = tuple(round(b + (c - b) * 0.6) for b, c in zip(theme.BOARD, CHALK))
    for step in range(4):
        along = step * 4.5 / 14.16
        center = ((24.5 + 9.5 * along) * unit, (40.5 - 10.5 * along) * unit)
        pygame.draw.circle(canvas, dot, center, 1 * unit)
    pygame.draw.circle(canvas, CHALK, (21.5 * unit, 45 * unit), 3.6 * unit)
    paddle = pygame.Rect(round(10 * unit), round(51 * unit), round(24 * unit), round(5 * unit))
    pygame.draw.rect(canvas, CHALK, paddle, border_radius=round(2.5 * unit))
    surface.blit(pygame.transform.smoothscale(canvas, rect.size), rect)


META = GameMeta(
    title="Bricks",
    blurb="Bounce the ball off your paddle and break every brick in the wall.",
    order=110,
    draw_icon=draw_icon,
)
