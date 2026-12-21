from games.fourinarow.shapes import draw_icon
from games.shared.meta import GameMeta

META = GameMeta(
    title="Four in a Row",
    blurb="Drop discs into the grid and line up four before the computer or a friend does.",
    order=60,
    draw_icon=draw_icon,
)
