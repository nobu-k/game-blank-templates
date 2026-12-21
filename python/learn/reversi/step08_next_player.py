"""
Step 8: pass, or end the game

After `player` has moved, it's usually the other player's turn. But a
player without a move has to pass, and when neither player can move, the
game is over. Return whose turn it is next:

  1. the other player, if they have a move;
  2. else `player` again, if they have a move: the other one passes;
  3. else None: the game is over.

legal_moves tells you who has a move.

Right now it's always the other player's turn. So when someone has no
move, the game gets stuck, and it never ends.
"""

from games.reversi.model import Board, Player
from learn.reversi.step06_legal_moves import legal_moves


def next_player(board: Board, player: Player) -> Player | None:
    # TODO: let players pass, and end the game.
    return "purple" if player == "yellow" else "yellow"
