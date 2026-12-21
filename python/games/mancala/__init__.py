from games.mancala.shapes import draw_icon
from games.shared.meta import GameMeta

META = GameMeta(
    title="Mancala",
    blurb="Sow stones around the board, one pit at a time. Land in your store to go again, and fill it the most.",
    order=75,
    draw_icon=draw_icon,
)
