/**
 * Step 8: pick a random word
 *
 * Right now every game has the same word, BANANA, because this function
 * always picks the first word on the list. There are hundreds to choose
 * from!
 *
 * `words` is a list of entries such as { word: 'CAT', category: 'Animals' }.
 * The category is the clue. Return one of the entries at random. For
 * example, with this list of four:
 *
 *     0  CAT    Animals
 *     1  APPLE  Food
 *     2  PARK   Places
 *     3  KITE   Toys
 *
 *     pickWord(words, () => 0)      --->   CAT, the first one
 *     pickWord(words, () => 0.5)    --->   PARK
 *     pickWord(words, () => 0.99)   --->   KITE, the last one
 *
 * Call `random()` to get a random number. It works like `Math.random()`:
 * the number is at least 0 and always less than 1, such as 0.7316. Multiply
 * it by the number of entries, and round down with `Math.floor` to get a
 * position on the list.
 */
import type { Entry } from '../../src/games/wordguess/types.ts'

export function pickWord(
  words: readonly Entry[],
  random: () => number = Math.random,
): Entry {
  // TODO: replace this line.
  return words[0]
}
