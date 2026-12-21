/**
 * Step 1: list the squares of a ship
 *
 * A ship is an object like this one:
 *
 *   { start: { col: 2, row: 3 }, length: 3, direction: 'across' }
 *
 * `start` is its left end, or its top end if its direction is 'down'.
 * Return a list of every square the ship covers, from the start onwards.
 * This one covers three squares in row 3:
 *
 *            col 2   col 3   col 4
 *   row 3:     #       #       #
 *
 *   [{ col: 2, row: 3 }, { col: 3, row: 3 }, { col: 4, row: 3 }]
 *
 * A ship that goes down keeps its column, and its row goes up by one with
 * each square instead. Row 0 is at the top of the grid, so higher rows are
 * further down.
 *
 * Right now you only get the start, so every ship is one square long. Try
 * to place yours: your carrier is a rowing boat.
 */
import type { Cell, Ship } from '../../src/games/seabattle/types.ts'

export function shipCells(ship: Ship): Cell[] {
  // TODO: replace this line.
  return [ship.start]
}
