"""
Step 4: sow the stones

The game calls this when `player` picks `pit`. Take all the stones out of
that pit, and drop them one at a time into the pits after it, one stone in
each, going round as your `next_pit` says.

Return two things: the new board, and `last`, the number of the pit or
store where the last stone landed. Sowing holds the two together:

    return Sowing(new_board, last)

  1. Copy the board: new_board = list(board). Leave `board` itself as it
     is, because the game still needs it.
  2. Remember how many stones are in `pit`, then set it to 0 in the copy.
  3. Start at `pit`. For each stone, go on to the next pit with
     `next_pit` and add 1 to it.
  4. Return the copy, and where you ended up.

With 13 stones or more, they go all the way round and one lands back in
`pit`. That's fine: you emptied it first.

Right now all the stones go straight into the player's store.
"""

from games.mancala.model import Board, Player, Sowing
from learn.mancala.step02_store_of import store_of
from learn.mancala.step03_next_pit import next_pit


def sow(board: Board, pit: int, player: Player) -> Sowing:
    # TODO: drop the stones one at a time into the pits after this one.
    new_board = list(board)
    new_board[store_of(player)] += new_board[pit]
    new_board[pit] = 0
    return Sowing(new_board, store_of(player))
