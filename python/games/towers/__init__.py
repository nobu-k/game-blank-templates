import pygame

from games.shared import theme, ui
from games.shared.meta import GameMeta

#: Partway through: two discs on the left peg, one in the middle, and the
#: smallest on its way to the right peg. (peg, level, width, color)
ICON_DISCS = [(0, 0, 19, theme.GREEN), (0, 1, 15, theme.BLUE), (1, 0, 11.5, theme.YELLOW), (2, 4, 8.5, theme.RED)]


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """The web version's 64 by 64 picture, scaled to rect."""

    def draw(big: pygame.Surface, scale: int) -> None:
        unit = rect.width * scale / 64

        def box(x: float, y: float, width: float, height: float, radius: float, color) -> None:
            shape = pygame.Rect(round(x * unit), round(y * unit), round(width * unit), round(height * unit))
            pygame.draw.rect(big, color, shape, border_radius=round(radius * unit))

        box(3, 50, 58, 6, 2, (59, 85, 104))
        for peg in range(3):
            box(13 + peg * 19 - 1.5, 24, 3, 26, 1.5, (139, 163, 179))
        for peg, level, width, color in ICON_DISCS:
            box(13 + peg * 19 - width / 2, 43.5 - level * 7, width, 6.5, 3.25, color)

    surface.blit(ui.smooth(rect.size, draw, background=theme.BOARD), rect)


META = GameMeta(
    title="Towers",
    blurb="Move the tower to the right peg, one disc at a time, never a disc on a smaller one.",
    order=38,
    draw_icon=draw_icon,
)
