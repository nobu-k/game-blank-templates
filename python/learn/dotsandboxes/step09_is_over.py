"""
Step 9: end the game

The game is over when every line is drawn. Return True then, and False
while there are lines left to draw.

state.lines holds the lines drawn so far, and state.size is the number of
boxes in a row. You have a function that lists every line of a board that
size.

Right now this always says False. So when the last line is drawn, nobody
wins: the game waits for a line that can't be drawn.
"""

from games.dotsandboxes.model import GameState
from learn.dotsandboxes.step02_all_lines import all_lines


def is_over(state: GameState) -> bool:
    # TODO: replace this line.
    return False
