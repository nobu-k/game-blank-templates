import pygame

from games.shared import theme
from games.shared.meta import GameMeta

#: An empty hole, the same as on the board.
HOLE = (11, 21, 29)


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """The cross-shaped board at the start: a peg in every hole but the center."""
    scale = rect.width / 64
    for x, y, width, height in [(4, 20, 56, 24), (20, 4, 24, 56)]:
        plate = pygame.Rect(rect.x + x * scale, rect.y + y * scale, width * scale, height * scale)
        pygame.draw.rect(surface, theme.BOARD_LINE, plate, border_radius=round(5 * scale))
    for row in range(7):
        for col in range(7):
            if not (2 <= col <= 4 or 2 <= row <= 4):
                continue
            center = (rect.x + (8 + col * 8) * scale, rect.y + (8 + row * 8) * scale)
            if (col, row) == (3, 3):
                pygame.draw.aacircle(surface, HOLE, center, 2.25 * scale)
            else:
                pygame.draw.aacircle(surface, theme.RED, center, 3 * scale)


META = GameMeta(
    title="Peg Solitaire",
    blurb="Jump a peg over another to take it off the board. Leave just one.",
    order=45,
    draw_icon=draw_icon,
)
