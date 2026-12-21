from games.dotsandboxes.shapes import draw_icon
from games.shared.meta import GameMeta

META = GameMeta(
    title="Dots and Boxes",
    blurb="Take turns joining dots. Close a box to claim it and draw again: most boxes wins.",
    order=65,
    draw_icon=draw_icon,
)
