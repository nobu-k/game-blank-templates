/**
 * Step 5: look all around
 *
 * A new disc can trap lines in all eight directions at once. A yellow disc
 * on + here flips all eight P's around it:
 *
 *     Y . Y . Y
 *     . P P P .
 *     Y P + P Y
 *     . P P P .
 *     Y . Y . Y
 *
 * The eight directions are in the list `DIRECTIONS`, imported below.
 * Return the discs that `flipsInDirection` finds in each of them, all
 * together in one list.
 *
 * Right now this looks only to the right, so only lines to the right of a
 * new disc flip.
 */
import { DIRECTIONS } from '../../src/games/reversi/types.ts'
import type { Board, Cell, Player } from '../../src/games/reversi/types.ts'
import { flipsInDirection } from './step04-flipsInDirection.ts'

export function flipsFor(board: Board, cell: Cell, player: Player): Cell[] {
  // TODO: look in all eight directions, not only to the right.
  return flipsInDirection(board, cell, { col: 1, row: 0 }, player)
}
