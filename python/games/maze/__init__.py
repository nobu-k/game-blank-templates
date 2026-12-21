from games.maze.pictures import draw_icon
from games.shared.meta import GameMeta

META = GameMeta(
    title="Maze",
    blurb="Find the way from the top left to the flag. Every round has a new maze.",
    order=58,
    draw_icon=draw_icon,
)
