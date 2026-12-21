/**
 * Step 1: put a peg in the guess
 *
 * When you click a color, or press a key from 1 to 6, the game calls this
 * function. `guess` is the list of colors you picked so far, and `color` is
 * the one you picked now. Colors are numbers:
 *
 *     0 red    1 yellow    2 blue    3 green    4 purple    5 white
 *
 * Return a new list with `color` added at the end:
 *
 *     addPeg([0, 2], 3)         --->   [0, 2, 3]
 *     addPeg([0, 2, 3, 1], 4)   --->   [0, 2, 3, 1]    it's full
 *
 * A guess has room for CODE_LENGTH pegs, which is 4. When it's full, return
 * it as it is.
 *
 * Right now this always returns `guess` as it is, so nothing happens when you
 * pick a color.
 *
 * Don't change `guess` itself, for example with `push`: return a new list.
 * All the functions in this game work that way, so a list never changes
 * behind your back. `[...guess, color]` is a new list with everything in
 * `guess`, and then `color`.
 */
import { CODE_LENGTH } from '../../src/games/codebreaker/types.ts'
import type { Code } from '../../src/games/codebreaker/types.ts'

export function addPeg(guess: Code, color: number): Code {
  // TODO: replace this line.
  return guess
}
