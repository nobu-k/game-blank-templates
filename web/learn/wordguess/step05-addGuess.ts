/**
 * Step 5: don't count a letter twice
 *
 * When you click or type a letter, the game calls this function to add it
 * to the list of guessed letters. Right now it adds the letter even when it
 * is in the list already. Try a wrong letter twice: two balloons pop. That
 * isn't fair!
 *
 * Return a new list with `letter` added at the end, or `guessed` as it is
 * if the letter is in it already:
 *
 *     addGuess([], 'A')           --->   ['A']
 *     addGuess(['A', 'B'], 'C')   --->   ['A', 'B', 'C']
 *     addGuess(['A', 'B'], 'A')   --->   ['A', 'B']        tried already
 *
 * Don't change `guessed` itself, for example with `push`: return a new
 * list. `[...guessed, letter]` is a new list with everything in `guessed`,
 * and then `letter`. All the functions in this game work that way, so a
 * list never changes behind your back.
 */
export function addGuess(
  guessed: readonly string[],
  letter: string,
): readonly string[] {
  // TODO: add the letter only if it isn't in the list yet.
  return [...guessed, letter]
}
