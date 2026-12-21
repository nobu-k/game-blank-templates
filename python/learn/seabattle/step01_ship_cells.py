"""
Step 1: list the squares of a ship

A ship looks like this one when Python prints it:

  Ship(start=Cell(col=2, row=3), length=3, direction='across')

start is its left end, or its top end if its direction is 'down'. Return
a list of every square the ship covers, from the start onwards. This one
covers three squares in row 3:

           col 2   col 3   col 4
  row 3:     #       #       #

  [Cell(col=2, row=3), Cell(col=3, row=3), Cell(col=4, row=3)]

A ship that goes down keeps its column, and its row goes up by one with
each square instead. Row 0 is at the top of the grid, so higher rows are
further down.

ship.start, ship.length and ship.direction are its parts, and
ship.start.col and ship.start.row the column and row of its start.
Cell(col, row) makes a new square.

Right now you only get the start, so every ship is one square long. Try
to place yours: your carrier is a rowing boat.
"""

from games.seabattle.model import Cell, Ship


def ship_cells(ship: Ship) -> list[Cell]:
    # TODO: replace this line.
    return [ship.start]
