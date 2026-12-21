from games.shared.meta import GameMeta
from games.wordguess.balloons import draw_icon

META = GameMeta(
    title="Word Guess",
    blurb="Find the hidden word one letter at a time, before all the balloons pop.",
    order=25,
    draw_icon=draw_icon,
)
