"""
Step 5: keep only the neighbors of the same color

Return the neighbors of `cell` whose tile has the same color as the tile at
`cell`. Right now this returns every neighbor, whatever its color.

You have already written the two functions you need: neighbors_of and
tile_at. Remember that tile_at can return None, both for the cell itself and
for a neighbor.
"""

from games.samegame.model import Board, Cell
from learn.samegame.step02_tile_at import tile_at
from learn.samegame.step04_neighbors_of import neighbors_of


def matching_neighbors(board: Board, cell: Cell) -> list[Cell]:
    # TODO: keep only the neighbors with a matching tile.
    return neighbors_of(cell)
