/**
 * Step 2: take a peg back
 *
 * When you press Backspace, or the button next to the colors, the game calls
 * this function. Return a new list without the last peg of `guess`:
 *
 *     removePeg([0, 2, 3])   --->   [0, 2]
 *     removePeg([5])         --->   []
 *
 * Right now this returns `guess` as it is, so there's no taking pegs back.
 *
 * Don't change `guess` with `pop`: make a new list. `list.slice(start, end)`
 * is a new list with the items of `list` from `start` up to, but not
 * including, `end`. What should it give for an empty guess?
 */
import type { Code } from '../../src/games/codebreaker/types.ts'

export function removePeg(guess: Code): Code {
  // TODO: replace this line.
  return guess
}
