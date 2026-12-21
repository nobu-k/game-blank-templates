/**
 * Step 9: list every code there is
 *
 * Under the board, set Possible codes to Show. The number at the top counts
 * the codes that could still be the hidden one. Before the first guess, that's
 * every code there is: 6 × 6 × 6 × 6 = 1,296. Right now this function returns
 * an empty list, so it says 0.
 *
 * Return every code of `length` pegs with colors from 0 up to, but not
 * including, `colors`, each of them once. For 2 pegs and 3 colors:
 *
 *     [0, 0]   [0, 1]   [0, 2]
 *     [1, 0]   [1, 1]   [1, 2]
 *     [2, 0]   [2, 1]   [2, 2]
 *
 * The order doesn't matter. One way to do it is to make all the codes one peg
 * longer at a time:
 *
 *   1. Start with a list of one code that has no pegs yet:
 *      `let codes: Code[] = [[]]`
 *   2. Repeat `length` times:
 *        - Make a new, empty list: `const longer: Code[] = []`
 *        - For each code in `codes`, and for each color from 0 up to
 *          `colors`, put a copy of the code with that color at the end into
 *          `longer`: `longer.push([...code, color])`
 *        - Then `codes = longer`.
 *   3. Return `codes`.
 *
 * The first time round, [] becomes [0], [1] and [2]. The second time, each
 * of those becomes three codes of 2 pegs, and so on.
 */
import type { Code } from '../../src/games/codebreaker/types.ts'

export function allCodes(length: number, colors: number): Code[] {
  // TODO: replace this line.
  return []
}
