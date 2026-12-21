"""
Step 9: end the game

You lose when it's your turn and you can't move: when you have no pieces
left, or when all of them are stuck.

`player` is the one whose turn it is. If `player` has no legal move,
return the other player: the winner. Otherwise nobody has won yet: return
None.

Right now nobody ever wins, so a game in which someone can't move gets
stuck instead of ending.
"""

from games.checkers.model import Board, Player
from learn.checkers.step08_legal_moves import legal_moves


def winner(board: Board, player: Player) -> Player | None:
    # TODO: replace this line.
    return None
