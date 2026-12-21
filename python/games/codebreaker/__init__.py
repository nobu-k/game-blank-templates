import pygame

from games.codebreaker.pegs import FILLS, WHITE
from games.shared import theme
from games.shared.theme import mix
from games.shared.meta import GameMeta

#: Three guesses at the code red, purple, white, blue: the last one cracks it.
ICON_ROWS = [([0, 2, 2, 1], 1, 1), ([3, 0, 5, 2], 2, 1), ([0, 4, 5, 2], 4, 0)]


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    scale = rect.width / 64
    for row, (guess, right, wrong) in enumerate(ICON_ROWS):
        y = 15 + row * 17
        for index, color in enumerate(guess):
            pygame.draw.aacircle(surface, FILLS[color][0], (rect.x + (8 + index * 11.5) * scale, rect.y + y * scale), 4.8 * scale)
        for index in range(4):
            center = (rect.x + (53.5 + index % 2 * 6) * scale, rect.y + (y - 3 + index // 2 * 6) * scale)
            if index < right:
                pygame.draw.aacircle(surface, WHITE, center, 2.2 * scale)
            elif index < right + wrong:
                pygame.draw.aacircle(surface, WHITE, center, 2.25 * scale, max(1, round(1.1 * scale)))
            else:
                pygame.draw.aacircle(surface, mix(theme.BOARD, theme.WHITE, 0.25), center, 1 * scale)


META = GameMeta(
    title="Code Breaker",
    blurb="Crack the hidden code of four colors. After each guess, markers tell you how close you came.",
    order=35,
    draw_icon=draw_icon,
)
