"""
Step 6: find the whole group

This is the heart of the game, and the biggest step. Take your time!

Right now this finds the tile at `start` and its matching neighbors. But
those have matching neighbors too, and so do those. Return a list of every
tile that can be reached this way, each of them once.

One way to do it:

  1. Make an empty list: group = []
  2. Inside this function, write another one, visit(cell):
       - Look up the tile at cell.
       - If there is no tile, or it's already in group, stop: return.
       - Add the tile to group.
       - Call visit for each of the cell's matching neighbors.
  3. Call visit(start).
  4. Return group.

A function that calls itself is called recursive. What would happen if it
didn't check whether the tile is already in group?
"""

from games.samegame.model import Board, Cell, Tile
from learn.samegame.step02_tile_at import tile_at
from learn.samegame.step05_matching_neighbors import matching_neighbors


def group_at(board: Board, start: Cell) -> list[Tile]:
    # TODO: replace all of this.
    if tile_at(board, start) is None:
        return []
    cells = [start] + matching_neighbors(board, start)
    return [tile_at(board, cell) for cell in cells if tile_at(board, cell) is not None]
