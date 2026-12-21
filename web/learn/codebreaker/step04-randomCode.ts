/**
 * Step 4: hide a random code
 *
 * Every new game gets its hidden code from this function. Right now that's
 * always [0, 0, 0, 0]: four reds. Press Give up to see it.
 *
 * Return a list of `length` random colors. Each one is a whole number from 0
 * up to, but not including, `colors`. The same color may come up more than
 * once.
 *
 * Call `random()` once for each peg. It works just like `Math.random()`: it
 * gives a number that is at least 0 and always less than 1, such as 0.7316.
 */
import type { Code } from '../../src/games/codebreaker/types.ts'

export function randomCode(
  length: number,
  colors: number,
  random: () => number = Math.random,
): Code {
  // TODO: replace this line.
  return [0, 0, 0, 0]
}
