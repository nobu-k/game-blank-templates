/**
 * Step 5: pencil in a digit, or rub it out
 *
 * When you're not sure yet which digit goes in a cell, you can pencil in the
 * ones that might, in small print. `marks` is the list of them for one cell,
 * such as [2, 7].
 *
 * Return a new list: with `digit` added if it isn't in `marks`, and without
 * it if it is. So typing a digit a second time rubs it out again:
 *
 *     toggleMark([2, 7], 5)    gives [2, 7, 5]
 *     toggleMark([2, 7], 7)    gives [2]
 *
 * The order doesn't matter: the game always draws a 1 in the top left corner
 * of the cell, a 5 in the middle and a 9 in the bottom right corner.
 *
 * As in step 4, make a new list rather than changing `marks`.
 *
 * Right now this returns `marks` as they are, so pencilling does nothing.
 */
import type { Marks } from '../../src/games/sudoku/types.ts'

export function toggleMark(marks: Marks, digit: number): Marks {
  // TODO: replace this line.
  return marks
}
