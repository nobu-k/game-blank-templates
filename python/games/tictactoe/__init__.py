from games.shared.meta import GameMeta
from games.tictactoe.shapes import draw_icon

META = GameMeta(
    title="Tic-Tac-Toe",
    blurb="Get three in a row before the computer or a friend does.",
    order=20,
    draw_icon=draw_icon,
)
