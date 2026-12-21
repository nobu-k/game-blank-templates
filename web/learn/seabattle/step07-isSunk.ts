/**
 * Step 7: sink a ship
 *
 * A ship sinks once every one of its squares has been hit. `shots` lists the
 * squares fired at so far, in any order, misses too. Return true if every
 * square of `ship` is in it, and false if not.
 *
 * Right now ships never sink, however often you hit them.
 */
import type { Cell, Ship } from '../../src/games/seabattle/types.ts'
import { shipCells } from './step01-shipCells.ts'
import { hasCell } from './step05-hasCell.ts'

export function isSunk(ship: Ship, shots: readonly Cell[]): boolean {
  // TODO: replace this line.
  return false
}
