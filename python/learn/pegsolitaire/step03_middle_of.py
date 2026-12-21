"""
Step 3: the hole in between

A peg jumps over its neighbor into the empty hole right behind it, and the
neighbor comes off the board:

    from  over  to              from  over  to
     o     o     .     --->      .     .     o

Return the cell halfway between from_ and to: that's where the peg that gets
jumped over is. For example, halfway between Cell(col=3, row=1) and
Cell(col=3, row=3) is Cell(col=3, row=2).

(The first one is called from_ because Python keeps the word from for itself,
as in "from ... import".)

Right now this returns to, so the game can't tell which peg a jump would take.
"""

from games.pegsolitaire.model import Cell


def middle_of(from_: Cell, to: Cell) -> Cell:
    # TODO: replace this line.
    return to
