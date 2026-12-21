/**
 * Step 9: find a sure thing for the Hint button
 *
 * When only one digit fits in an empty cell, that digit has to go there.
 * Return the first such cell, counting from 0, together with its digit, as
 * an object such as `{ cell: 2, digit: 6 }`. If no empty cell has exactly one
 * candidate, return null.
 *
 * Watch out: a cell that already holds a digit often has just one candidate
 * too, its own digit. Skip those.
 *
 * Right now this returns null, so Hint never finds anything.
 */
import type { Grid, Single } from '../../src/games/sudoku/types.ts'
import { candidates } from './step08-candidates.ts'

export function singleCandidate(grid: Grid): Single | null {
  // TODO: replace this line.
  return null
}
