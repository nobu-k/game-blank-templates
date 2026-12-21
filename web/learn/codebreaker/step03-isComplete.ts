/**
 * Step 3: know when a guess is ready
 *
 * A guess can be checked once it has all its pegs: CODE_LENGTH, which is 4.
 * Return true when `guess` has that many, and false when it has fewer.
 *
 * Right now this always returns false, so the Check button stays pale and
 * Enter does nothing.
 */
import { CODE_LENGTH } from '../../src/games/codebreaker/types.ts'
import type { Code } from '../../src/games/codebreaker/types.ts'

export function isComplete(guess: Code): boolean {
  // TODO: replace this line.
  return false
}
