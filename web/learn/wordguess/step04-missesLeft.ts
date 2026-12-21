/**
 * Step 4: pop a balloon for every wrong letter
 *
 * You start with 7 balloons. Each wrong letter pops one, and when they are
 * all gone, the game is over and shows the word. This function counts the
 * balloons that are left.
 *
 * `guessed` is the list of letters guessed so far, and `chances` is the
 * number of balloons at the start. Return `chances`, minus one for every
 * letter in `guessed` that is not in `word`:
 *
 *     missesLeft('CAT', [], 7)                     --->   7
 *     missesLeft('CAT', ['A', 'B'], 7)             --->   6    B is wrong
 *     missesLeft('CAT', ['X', 'C', 'Y', 'Z'], 7)   --->   4
 *
 * Right now this returns `chances`, so no balloon ever pops.
 *
 * Your `isMiss` from step 3 tells you whether a letter is wrong. Go through
 * `guessed` with a loop, and count.
 */
import { isMiss } from './step03-isMiss.ts'

export function missesLeft(
  word: string,
  guessed: readonly string[],
  chances: number,
): number {
  // TODO: replace this line.
  return chances
}
