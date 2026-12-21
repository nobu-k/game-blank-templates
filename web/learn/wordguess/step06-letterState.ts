/**
 * Step 6: color the keys
 *
 * The keys under the board can show which letters you tried: green for a
 * letter in the word, crossed out for a wrong one. A key you used can't be
 * pressed again. This function tells each key how to look.
 *
 * Return one of three words:
 *
 *   - 'unused' if `letter` isn't in `guessed`
 *   - 'wrong'  if it is in `guessed`, but not in `word`
 *   - 'right'  if it is in `guessed`, and in `word` too
 *
 *     letterState('CAT', ['A', 'B'], 'A')   --->   'right'
 *     letterState('CAT', ['A', 'B'], 'B')   --->   'wrong'
 *     letterState('CAT', ['A', 'B'], 'T')   --->   'unused'    not tried yet
 *
 * Right now every key is 'unused', so they all look the same.
 *
 * Your `isMiss` from step 3 helps here too. A function can have more than
 * one `return`: it stops at the first one it gets to.
 */
import type { LetterState } from '../../src/games/wordguess/types.ts'
import { isMiss } from './step03-isMiss.ts'

export function letterState(
  word: string,
  guessed: readonly string[],
  letter: string,
): LetterState {
  // TODO: replace this line.
  return 'unused'
}
