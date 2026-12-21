from games.blocks.pictures import draw_icon
from games.shared.meta import GameMeta

META = GameMeta(
    title="Falling Blocks",
    blurb="Turn and move the falling pieces to fill whole rows before the pile reaches the top.",
    order=120,
    draw_icon=draw_icon,
)
