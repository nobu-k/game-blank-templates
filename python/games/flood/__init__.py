import pygame

from games.flood.look import FILLS
from games.shared.meta import GameMeta

#: A small board: the blue region from the top-left corner has its outline.
ICON = [[2, 2, 2, 1], [3, 0, 2, 1], [2, 2, 2, 3], [1, 4, 3, 0]]
REGION = {(0, 0), (1, 0), (2, 0), (2, 1), (0, 2), (1, 2), (2, 2)}
#: The region's outline, in the icon's 64 units: M8 8H44V44H8V32H32V20H8Z.
OUTLINE = [(8, 8), (44, 8), (44, 44), (8, 44), (8, 32), (32, 32), (32, 20), (8, 20)]


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    scale = rect.width / 64
    for y, row in enumerate(ICON):
        for x, color in enumerate(row):
            inset = 0 if (x, y) in REGION else 1
            square = pygame.Rect(
                round(rect.x + (8 + x * 12 + inset) * scale),
                round(rect.y + (8 + y * 12 + inset) * scale),
                round((12 - 2 * inset) * scale),
                round((12 - 2 * inset) * scale),
            )
            pygame.draw.rect(surface, FILLS[color][0], square, border_radius=0 if inset == 0 else round(2.5 * scale))
    points = [(rect.x + x * scale, rect.y + y * scale) for x, y in OUTLINE]
    pygame.draw.lines(surface, (13, 22, 29), True, points, max(1, round(4 * scale)))
    pygame.draw.lines(surface, (255, 255, 255), True, points, max(1, round(1.75 * scale)))


META = GameMeta(
    title="Flood",
    blurb="Pick colors to flood the board from the top-left corner. Fill it within the moves.",
    order=55,
    draw_icon=draw_icon,
)
