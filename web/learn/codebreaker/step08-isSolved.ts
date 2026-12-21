/**
 * Step 8: notice when the code is cracked
 *
 * `answer` is what the game said about a guess, such as
 * `{ rightPlace: 2, wrongPlace: 1 }`. Return true when it means that the
 * guess is the code: all CODE_LENGTH pegs, which is 4, have the right color
 * in the right place.
 *
 * Right now this always returns false, so even four dots don't end the game.
 */
import { CODE_LENGTH } from '../../src/games/codebreaker/types.ts'
import type { Answer } from '../../src/games/codebreaker/types.ts'

export function isSolved(answer: Answer): boolean {
  // TODO: replace this line.
  return false
}
