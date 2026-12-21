/**
 * Step 7: answer a guess
 *
 * This is the rule that makes the game, and the hardest step. Take your time!
 *
 * Return the game's answer to `guess`: an object with two numbers.
 *
 *   - `rightPlace`: pegs of a right color in the right place (the dots)
 *   - `wrongPlace`: pegs of a right color in the wrong place (the rings)
 *
 * A color counts only as often as it is in the code. Right now this gets that
 * wrong: it gives a ring to every peg whose color is anywhere in the code.
 *
 *     code    red    blue   green  green
 *     guess   blue   red    blue   blue
 *
 * The code has one blue, so the three blues of the guess are worth only one
 * ring. With the ring for red, that makes 0 dots and 2 rings. Right now this
 * gives 4 rings.
 *
 * One way to do it right:
 *
 *   1. `rightPlace` is what your `exactMatches` gives.
 *   2. Count the colors of the code and of the guess with `colorCounts`.
 *   3. For each color, the smaller of its two counts is how many pegs of that
 *      color are right. Add them up for all 6 colors:
 *
 *                  in the code   in the guess   right
 *          red          1              1           1
 *          blue         1              3           1
 *          green        2              0           0
 *                                                ---
 *                                                  2
 *
 *   4. That total has the pegs in the right place in it too. Take those away,
 *      and what's left is `wrongPlace`.
 *
 * `Math.min(a, b)` gives the smaller of `a` and `b`.
 */
import type { Answer, Code } from '../../src/games/codebreaker/types.ts'
import { exactMatches } from './step05-exactMatches.ts'
import { colorCounts } from './step06-colorCounts.ts'

export function answer(code: Code, guess: Code): Answer {
  // TODO: replace all of this.
  const inCode = colorCounts(code)
  let wrongPlace = 0
  for (let i = 0; i < guess.length; i++) {
    if (guess[i] !== code[i] && inCode[guess[i]] > 0) wrongPlace++
  }
  return { rightPlace: exactMatches(code, guess), wrongPlace }
}
