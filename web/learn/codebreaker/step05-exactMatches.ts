/**
 * Step 5: count the pegs in the right place
 *
 * After each guess, the game shows a dot for every peg that has the right
 * color in the right place. This function counts them.
 *
 * Compare the code and the guess place by place: is `code[0]` the same as
 * `guess[0]`? Is `code[1]` the same as `guess[1]`? And so on. Return how
 * many places are the same.
 *
 *     code    red    blue   blue   green
 *     guess   red    red    blue   white
 *             same   -      same   -          --->   2
 *
 * Right now this returns 0, so no guess ever gets a dot.
 */
import type { Code } from '../../src/games/codebreaker/types.ts'

export function exactMatches(code: Code, guess: Code): number {
  // TODO: replace this line.
  return 0
}
