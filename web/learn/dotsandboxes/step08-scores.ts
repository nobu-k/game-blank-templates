/**
 * Step 8: keep score
 *
 * `owners` has a row for each row of boxes, with the owner of each box:
 * 'blue', 'red', or null for a box that nobody has yet.
 *
 *     [['blue', 'red', null],
 *      ['blue', null, null],        2 blue boxes and 2 red ones:
 *      [null, null, 'red']]         { blue: 2, red: 2 }
 *
 * Return an object with the number of boxes each player has.
 *
 * Right now this says 0 for both, so the numbers at the top never change.
 */
import type { Owners, Scores } from '../../src/games/dotsandboxes/types.ts'

export function scores(owners: Owners): Scores {
  // TODO: replace this line.
  return { blue: 0, red: 0 }
}
