/**
 * Step 8: solve it!
 *
 * This is the brain behind the Watch button, and the biggest step. Take
 * your time!
 *
 * Return the list of moves that takes a tower of `size` discs from peg
 * `from` to peg `to`. A move is an object such as `{ from: 0, to: 2 }`:
 * take the top disc of peg 0 and put it on peg 2.
 *
 * Here's the trick. The largest disc has to move at some point. When it
 * does, all the smaller discs must be out of its way, on the spare peg:
 *
 *       1        |        |             |        |        |
 *      222       |        |             |        1        |
 *     33333      |        |           33333     222       |
 *   ---------------------------     ---------------------------
 *   the start                       the smaller discs go to the
 *                                   spare peg, here the middle one
 *
 *       |        |        |             |        |        1
 *       |        1        |             |        |       222
 *       |       222     33333           |        |      33333
 *   ---------------------------     ---------------------------
 *   the largest disc goes across    the smaller discs go on top
 *
 * Moving the smaller discs is the same puzzle again, with one disc fewer.
 * So this function can call itself to solve it:
 *
 *   1. If `size` is 0, there's nothing to move: return an empty list.
 *   2. Find the spare peg: `const spare = spareOf(from, to)`.
 *   3. Get the moves that take the `size - 1` smaller discs from `from` to
 *      `spare`: `const before = solve(size - 1, from, spare)`.
 *   4. The move of the largest disc is `{ from, to }`.
 *   5. Get the moves that take the smaller discs from `spare` to `to`, the
 *      same way as in 3, and call them `after`.
 *   6. Return all the moves in one list: `[...before, { from, to }, ...after]`
 *
 * A function that calls itself is called recursive. Point 1 makes sure it
 * stops: each call has one disc fewer, until there are none left.
 *
 * Right now this moves the two smallest discs and stops, whatever the size.
 */
import type { Move } from '../../src/games/towers/types.ts'
import { spareOf } from './step07-spareOf.ts'

export function solve(size: number, from: number, to: number): Move[] {
  // TODO: replace all of this.
  const spare = spareOf(from, to)
  return [
    { from, to: spare },
    { from, to },
    { from: spare, to },
  ]
}
