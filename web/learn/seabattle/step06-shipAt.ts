/**
 * Step 6: hit something
 *
 * Return the ship of `fleet` that covers `cell`, or undefined if that
 * square is open water. Your `shipCells` and `hasCell` can tell whether a
 * ship covers it.
 *
 * Right now there is never a ship anywhere, so every shot is a miss: yours,
 * and the computer's too.
 */
import type { Cell, Fleet, Ship } from '../../src/games/seabattle/types.ts'
import { shipCells } from './step01-shipCells.ts'
import { hasCell } from './step05-hasCell.ts'

export function shipAt(fleet: Fleet, cell: Cell): Ship | undefined {
  // TODO: replace this line.
  return undefined
}
