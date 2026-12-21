/**
 * Step 10: notice a solved puzzle
 *
 * Return true if every cell holds a digit and no digit clashes, and false
 * otherwise.
 *
 * Right now this always returns false, so the game never ends: even when the
 * grid is full and nothing is red, the clock keeps running.
 */
import type { Grid } from '../../src/games/sudoku/types.ts'
import { conflicts } from './step07-conflicts.ts'

export function isSolved(grid: Grid): boolean {
  // TODO: replace this line.
  return false
}
