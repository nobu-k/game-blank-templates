/**
 * Step 6: check a line
 *
 * A line is done when the runs of its filled squares are exactly the numbers
 * of its clue, in the same order:
 *
 *     line          its runs    clue       done?
 *
 *     # # . # .     2 1         2 1        yes
 *     # . # # .     1 2         2 1        no: the order is wrong
 *     # # # x #     3 1         3          no: one run too many
 *     # . . . .     1           1 1        no: one run too few
 *     . x . x       (none)      (none)     yes
 *
 * Return true if `runsOf(line)` holds the same numbers as `clue`, in the same
 * order, and false if it doesn't.
 *
 * Careful: === can't compare two lists. It's true only for the very same
 * list, not for two lists that hold the same numbers.
 *
 * Right now this always returns false, so the numbers never turn grey.
 */
import type { Clue, Line } from '../../src/games/nonogram/types.ts'
import { runsOf } from './step05-runsOf.ts'

export function lineDone(line: Line, clue: Clue): boolean {
  // TODO: replace this line.
  return false
}
