from games.checkers.pieces import draw_icon
from games.shared.meta import GameMeta

META = GameMeta(
    title="Checkers",
    blurb="Move diagonally and jump over your opponent’s pieces to take them. Reach the far side to crown a king.",
    order=105,
    draw_icon=draw_icon,
)
