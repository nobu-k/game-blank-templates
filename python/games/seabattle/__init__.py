import pygame

from games.seabattle.shapes import HULL, LABEL, SMOOTH, SPLASH, quad, stroke
from games.shared import theme
from games.shared.meta import GameMeta


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """A corner of the enemy grid: a ship with one square hit, and two misses.
    The web version's 64 x 64 icon, scaled to rect."""
    size = rect.width * SMOOTH
    big = pygame.Surface((size, size), pygame.SRCALPHA)
    big.fill((*theme.BOARD_LINE, 0))
    k = size / 64

    def at(x: float, y: float) -> tuple[float, float]:
        return x * k, y * k

    for index in range(16):
        x, y = 8 + index % 4 * 12, 8 + index // 4 * 12
        pygame.draw.rect(big, theme.BOARD_LINE, pygame.Rect(round(x * k), round(y * k), round(11 * k), round(11 * k)), border_radius=round(2.5 * k))
    hull = [at(10.5, 22.5), at(37.5, 22.5)]
    hull += quad(at(37.5, 22.5), at(41.5, 22.5), at(44, 28))
    hull += quad(at(44, 28), at(41.5, 33.5), at(37.5, 33.5))
    hull.append(at(10.5, 33.5))
    hull += quad(at(10.5, 33.5), at(9, 33.5), at(9, 32), 4)
    hull.append(at(9, 24))
    hull += quad(at(9, 24), at(9, 22.5), at(10.5, 22.5), 4)
    pygame.draw.polygon(big, HULL, hull)
    for x in (13.5, 25.5):
        pygame.draw.circle(big, LABEL, at(x, 28), 1.6 * k)
    pygame.draw.circle(big, theme.RED, at(37.5, 28), 4.6 * k)
    for line in ([at(35.4, 25.9), at(39.6, 30.1)], [at(39.6, 25.9), at(35.4, 30.1)]):
        stroke(big, theme.RED_INK, line, 1.6 * k, closed=False, round_caps=True)
    for x, y in ((49.5, 16), (25.5, 52)):
        pygame.draw.circle(big, SPLASH, at(x, y), 3.1 * k, round(1.4 * k))
    pygame.draw.circle(big, theme.YELLOW, at(49.5, 52), 4.3 * k, round(1.4 * k))
    for line in ([at(49.5, 45.5), at(49.5, 48.1)], [at(49.5, 55.9), at(49.5, 58.5)], [at(43, 52), at(45.6, 52)], [at(53.4, 52), at(56, 52)]):
        stroke(big, theme.YELLOW, line, 1.4 * k, closed=False, round_caps=True)
    surface.blit(pygame.transform.smoothscale(big, rect.size), rect.topleft)


META = GameMeta(
    title="Sea Battle",
    blurb="Hide your fleet and take turns firing at the computer’s. Sink all its ships before it sinks yours.",
    order=85,
    draw_icon=draw_icon,
)
