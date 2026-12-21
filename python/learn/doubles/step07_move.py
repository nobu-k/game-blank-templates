"""
Step 7: move every way

Right now ← moves the tiles left, and → turns the board twice, moves it
left and turns it back. ↑ and ↓ still move left. Make every arrow work.

Each quarter turn clockwise puts another edge of the board on the left:

    direction   turns before moving left
    "left"      0
    "right"     2
    "down"      ?
    "up"        ?

Work out the turns for down and up: after one turn, which edge of the
board is on the left? Then:

  1. Turn the board that many times with rotate, in a loop.
  2. Move it left with move_left.
  3. Turn the new board back. Four turns make a whole turn, so turn it as
     many times as it takes to make four in all.
  4. Return the turned-back board and the points from move_left, as a
     Moved(board, points).
"""

from games.doubles.model import Board, Direction, Moved
from learn.doubles.step05_move_left import move_left
from learn.doubles.step06_rotate import rotate


def move(board: Board, direction: Direction) -> Moved:
    # TODO: replace all of this.
    if direction != "right":
        return move_left(board)
    moved = move_left(rotate(rotate(board)))
    return Moved(rotate(rotate(moved.board)), moved.points)
