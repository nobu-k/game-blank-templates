"""
Step 3: take turns

Red always begins, then yellow, then red again, and so on. So whenever red
and yellow have dropped equally many discs, it's red's turn. Otherwise red
is one disc ahead, and it's yellow's turn.

    . . . . . . .
    . . . . . . .
    . . . . . . .      two red discs and one yellow: it's yellow's turn
    . . . . . . .
    . . . Y . . .
    . . R R . . .

Count the discs of each color, and return whose turn it is: 'red' or
'yellow'. The game drops that disc into the column you pick.

Right now it's always red's turn.
"""

from games.fourinarow.model import Board, Disc


def next_disc(board: Board) -> Disc:
    # TODO: replace this line.
    return "red"
