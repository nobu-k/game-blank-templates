from games.fivedice.dice import draw_icon
from games.shared.meta import GameMeta

META = GameMeta(
    title="Five Dice",
    blurb="Roll five dice up to three times a turn, then score them in one of 13 rows.",
    order=68,
    draw_icon=draw_icon,
)
