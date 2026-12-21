/**
 * Step 3: shuffle the deck
 *
 * The deck comes out of your `newDeck` in order, so every round deals the
 * same cards. Before each round, the game passes the deck to this function
 * to mix it up.
 *
 * Return a new list with the same cards as `deck`, in a random order. Leave
 * `deck` itself unchanged. Here is a way in which every order is equally
 * likely:
 *
 *   1. Make a copy of the deck: `const result = [...deck]`
 *   2. Go through the positions from the last one down to 1. For each
 *      position `i`:
 *        - pick a random position `j` from 0 up to and including `i`:
 *          `const j = Math.floor(random() * (i + 1))`
 *        - swap the cards at `i` and `j`.
 *   3. Return `result`.
 *
 * It's like drawing cards from a hat: the last place gets a random card, the
 * place before it a random one of those left, and so on.
 *
 * Call `random()` to get a random number. It works just like
 * `Math.random()`: the number is at least 0 and always less than 1.
 */
import type { Card } from '../../src/games/twentyone/types.ts'

export function shuffle(
  deck: readonly Card[],
  random: () => number = Math.random,
): Card[] {
  // TODO: shuffle the copy before you return it.
  const result = [...deck]
  return result
}
