"""
Step 6: find the moves

You may only put a disc on an empty square where it flips at least one of
the other player's discs. Return all those cells for `player`, row by row
from the top left.

At the start, yellow has four moves, marked *:

    . . . * . . . .      row 2
    . . * P Y . . .      row 3
    . . . Y P * . .      row 4
    . . . . * . . .      row 5

The dots on the board show this list, and the computer picks its moves
from it. Right now it holds every empty square, so you can play anywhere,
even where nothing flips.
"""

from games.reversi.model import SIZE, Board, Cell, Player
from learn.reversi.step01_piece_at import piece_at
from learn.reversi.step05_flips_for import flips_for


def legal_moves(board: Board, player: Player) -> list[Cell]:
    # TODO: keep only the cells where a disc of `player` flips something.
    moves = []
    for row in range(SIZE):
        for col in range(SIZE):
            if piece_at(board, Cell(col, row)) is None:
                moves.append(Cell(col, row))
    return moves
