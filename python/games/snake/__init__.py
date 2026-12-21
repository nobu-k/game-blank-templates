import pygame

from games.shared import theme
from games.shared.meta import GameMeta
from games.snake.sprites import stroke, svg_path

#: From the tail to the neck, as column, row and size.
ICON_BODY = [(0, 0, 0.7), (1, 0, 0.85), (2, 0, 1), (3, 0, 1), (3, 1, 1), (3, 2, 1)]


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """The web version's icon: a snake looking left at an apple, in a 64 by 64 box."""
    scale = 4
    unit = rect.width * scale / 64
    canvas = pygame.Surface((rect.width * scale, rect.height * scale), pygame.SRCALPHA)

    def x(col: float) -> float:
        return (6.5 + col * 13) * unit

    def y(row: float) -> float:
        return (13 + row * 13) * unit

    for col, row, size in ICON_BODY:
        side = 12 * size * unit
        part = pygame.Rect(x(col) + (6 - 6 * size) * unit, y(row) + (6 - 6 * size) * unit, side, side)
        pygame.draw.rect(canvas, theme.GREEN, part, border_radius=round(3.6 * size * unit))
    # The head, looking left at the apple
    pygame.draw.rect(canvas, theme.GREEN, pygame.Rect(x(2), y(2), 12 * unit, 12 * unit), border_radius=round(5 * unit))
    for dy in (3.6, 8.4):
        pygame.draw.circle(canvas, theme.WHITE, (x(2) + 4 * unit, y(2) + dy * unit), 2 * unit)
        pygame.draw.circle(canvas, theme.BOARD, (x(2) + 3.2 * unit, y(2) + dy * unit), 1 * unit)
    pygame.draw.circle(canvas, theme.RED, (x(0) + 6 * unit, y(2) + 6.8 * unit), 5.4 * unit)
    for points in svg_path("M12.5 41c0-1.4.4-2.4 1.2-3.2"):
        stroke(canvas, points, theme.YELLOW_INK, 1.3, unit)
    leaf = pygame.Surface((round(4.8 * unit), round(2.4 * unit)), pygame.SRCALPHA)
    pygame.draw.ellipse(leaf, theme.GREEN, leaf.get_rect())
    leaf = pygame.transform.rotate(leaf, 25)
    canvas.blit(leaf, leaf.get_rect(center=(x(0) + 9 * unit, y(2) - 0.4 * unit)))
    surface.blit(pygame.transform.smoothscale(canvas, rect.size), rect)


META = GameMeta(
    title="Snake",
    blurb="Steer the snake to the apples. Each one makes it longer, and faster.",
    order=50,
    draw_icon=draw_icon,
)
