/**
 * Step 7: solve the puzzle
 *
 * The puzzle is solved when every row and every column is done. `clues.rows`
 * is a list of the clues of the rows, from the top, and `clues.columns` a
 * list of the clues of the columns, from the left. Each clue is a list of
 * numbers, such as [2, 1].
 *
 * Return true if every row of `grid` is done with its clue, and every column
 * too. If one line isn't done, return false. Your rowOf, columnOf and
 * lineDone do most of the work.
 *
 * Don't compare the grid with the hidden picture! Some clues fit more than
 * one picture, and then any of them counts. Random puzzles can be like that.
 *
 * Right now this always returns false, so the game never ends.
 */
import type { Clues, Grid } from '../../src/games/nonogram/types.ts'
import { rowOf } from './step03-rowOf.ts'
import { columnOf } from './step04-columnOf.ts'
import { lineDone } from './step06-lineDone.ts'

export function isSolved(grid: Grid, clues: Clues): boolean {
  // TODO: replace this line.
  return false
}
