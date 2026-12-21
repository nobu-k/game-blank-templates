"""
Step 10: take back a move

state.present is the turn on the screen: its board and its score.
state.previous is the turn before the last move. It is None at the start
of a game, and right after an undo.

Return a new state in which:

  - present is state.previous,
  - previous is None, so you can only take back one move,
  - everything else is the same as in state.

If state.previous is None, there is nothing to take back: return state
itself.

Don't change state: make a new one. None of your functions has ever
changed a board, only made new ones. That's why the board from before the
move is still there to go back to.
"""

from dataclasses import replace

from games.doubles.model import GameState


def undo(state: GameState) -> GameState:
    # TODO: replace this line.
    return state
