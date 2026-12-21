from games.shared.meta import GameMeta
from games.twentyone.pictures import draw_icon

META = GameMeta(
    title="Twenty-One",
    blurb="Draw cards to get closer to 21 than the dealer without going over, and win chips.",
    order=95,
    draw_icon=draw_icon,
)
