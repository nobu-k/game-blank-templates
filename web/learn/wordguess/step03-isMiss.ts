/**
 * Step 3: spot a wrong letter
 *
 * After each guess, the line under the board says whether the letter is in
 * the word, and wrong letters are listed beside the balloons. This function
 * tells the game which letters are wrong.
 *
 * Return true if `letter` is not in `word`, and false if it is:
 *
 *     isMiss('CAT', 'B')   --->   true     there's no B in CAT
 *     isMiss('CAT', 'A')   --->   false
 *
 * Right now this always returns false, so the game says yes to every letter.
 *
 * Strings have `includes` too: 'CAT'.includes('A') is true. And `!` turns
 * true into false, and false into true.
 */
export function isMiss(word: string, letter: string): boolean {
  // TODO: replace this line.
  return false
}
