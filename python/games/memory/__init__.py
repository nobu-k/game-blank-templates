import pygame

from games.memory.pictures import draw_picture
from games.shared.meta import GameMeta

CARD_WHITE = (242, 245, 247)
CARD_BACK = (42, 93, 148)


def draw_icon(surface: pygame.Surface, rect: pygame.Rect) -> None:
    """Two cards face down, and a pair of hearts that was found."""
    scale = rect.width / 64
    for x, y, is_up in [(7, 7, True), (33, 7, False), (7, 33, False), (33, 33, True)]:
        card = pygame.Rect(rect.x + round(x * scale), rect.y + round(y * scale), round(24 * scale), round(24 * scale))
        if is_up:
            pygame.draw.rect(surface, CARD_WHITE, card, border_radius=round(4 * scale))
            heart = card.inflate(round(card.width * 0.1), round(card.height * 0.1))
            draw_picture(surface, 6, heart)
        else:
            pygame.draw.rect(surface, CARD_BACK, card, border_radius=round(4 * scale))
            frame = card.inflate(-round(6 * scale), -round(6 * scale))
            pygame.draw.rect(surface, (87, 133, 184), frame, width=1, border_radius=round(2 * scale))
            cx, cy, r = card.centerx, card.centery, 5 * scale
            pygame.draw.polygon(surface, (98, 142, 192), [(cx, cy - r), (cx + r, cy), (cx, cy + r), (cx - r, cy)])


META = GameMeta(
    title="Memory",
    blurb="Turn over two cards at a time and find all the pairs in as few turns as you can.",
    order=30,
    draw_icon=draw_icon,
)
