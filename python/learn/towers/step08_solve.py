"""
Step 8: solve it!

This is the brain behind the Watch button, and the biggest step. Take
your time!

Return the list of moves that takes a tower of size discs from peg from_
to peg to. A move is a Move such as Move(0, 2): take the top disc of
peg 0 and put it on peg 2.

Here's the trick. The largest disc has to move at some point. When it
does, all the smaller discs must be out of its way, on the spare peg:

      1        |        |             |        |        |
     222       |        |             |        1        |
    33333      |        |           33333     222       |
  ---------------------------     ---------------------------
  the start                       the smaller discs go to the
                                  spare peg, here the middle one

      |        |        |             |        |        1
      |        1        |             |        |       222
      |       222     33333           |        |      33333
  ---------------------------     ---------------------------
  the largest disc goes across    the smaller discs go on top

Moving the smaller discs is the same puzzle again, with one disc fewer.
So this function can call itself to solve it:

  1. If size is 0, there's nothing to move: return an empty list.
  2. Find the spare peg: spare = spare_of(from_, to).
  3. Get the moves that take the size - 1 smaller discs from from_ to
     spare: before = solve(size - 1, from_, spare).
  4. The move of the largest disc is Move(from_, to).
  5. Get the moves that take the smaller discs from spare to to, the
     same way as in 3, and call them after.
  6. Return all the moves in one list: before + [Move(from_, to)] + after

A function that calls itself is called recursive. Point 1 makes sure it
stops: each call has one disc fewer, until there are none left.

Right now this moves the two smallest discs and stops, whatever the size.
"""

from games.towers.model import Move
from learn.towers.step07_spare_of import spare_of


def solve(size: int, from_: int, to: int) -> list[Move]:
    # TODO: replace all of this.
    spare = spare_of(from_, to)
    return [Move(from_, spare), Move(from_, to), Move(spare, to)]
