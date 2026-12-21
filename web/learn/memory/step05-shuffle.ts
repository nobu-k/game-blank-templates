/**
 * Step 5: shuffle the cards
 *
 * The two cards of a pair lie side by side, so the game is far too easy.
 * Before a game, this function gets the pictures from your `makePairs` and
 * mixes them up.
 *
 * Return a new list with the same numbers as `list`, in a random order.
 * Leave `list` itself unchanged. Here is a way to do it in which every order
 * is equally likely:
 *
 *   1. Make a copy of the list: `const result = [...list]`
 *   2. Go through the positions from the last one down to 1. For each
 *      position `i`:
 *        - pick a random position `j` from 0 up to and including `i`:
 *          `const j = Math.floor(random() * (i + 1))`
 *        - swap the numbers at `i` and `j`.
 *   3. Return `result`.
 *
 * It's like drawing numbers from a hat: the last place gets a random one, the
 * place before it a random one of those left, and so on.
 *
 * Call `random()` to get a random number. It works just like
 * `Math.random()`: the number is at least 0 and always less than 1.
 */
export function shuffle(
  list: readonly number[],
  random: () => number = Math.random,
): number[] {
  // TODO: shuffle the copy before you return it.
  const result = [...list]
  return result
}
