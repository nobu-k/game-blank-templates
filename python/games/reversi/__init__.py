from games.reversi.discs import draw_icon
from games.shared.meta import GameMeta

META = GameMeta(
    title="Reversi",
    blurb="Trap your opponent’s discs between yours to flip them. Most discs wins.",
    order=100,
    draw_icon=draw_icon,
)
