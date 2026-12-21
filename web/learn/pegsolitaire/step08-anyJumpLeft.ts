/**
 * Step 8: is the game over?
 *
 * The game ends when no peg can jump any more. Return true if any peg on the
 * board still has a jump, and false if none has. Right now this always says
 * true, so the game never ends.
 *
 * Go through every cell of the grid, with a loop over the rows and another
 * one over the columns inside it. As soon as `jumpsFrom` finds a jump for a
 * cell, return true: no need to look any further. If the loops finish without
 * finding one, return false.
 *
 * You don't have to check for a peg first: for an empty hole or a corner,
 * `jumpsFrom` finds nothing.
 */
import type { Board } from '../../src/games/pegsolitaire/types.ts'
import { jumpsFrom } from './step06-jumpsFrom.ts'

export function anyJumpLeft(board: Board): boolean {
  // TODO: replace this line.
  return true
}
