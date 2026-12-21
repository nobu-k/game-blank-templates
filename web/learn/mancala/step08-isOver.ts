/**
 * Step 8: the end
 *
 * The game is over as soon as all six pits on one side are empty, on
 * either side. Return true then, and false while both players still have
 * stones in their pits. The stores don't count.
 *
 * Right now this always says false. So when one side runs out, the game
 * goes on, and gets stuck when that player has to sow.
 */
import type { Board } from '../../src/games/mancala/types.ts'
import { pitsOf } from './step01-pitsOf.ts'

export function isOver(board: Board): boolean {
  // TODO: replace this line.
  return false
}
