/**
 * Step 2: guess by typing
 *
 * When you press a key, the game calls this function with the name of the
 * key: 'a' for the A key, or 'A' while Shift is held down. Other keys have
 * names too, such as 'Enter', 'Shift', '7' and ' ' (the space bar).
 *
 * Return the capital letter for a letter key, and null for any other key:
 *
 *     letterForKey('a')       --->   'A'
 *     letterForKey('Q')       --->   'Q'
 *     letterForKey('Enter')   --->   null
 *     letterForKey('7')       --->   null
 *
 * Right now this returns null for every key, so typing does nothing.
 *
 * `key.toUpperCase()` gives the name in capitals. ALPHABET is the string
 * 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', and `ALPHABET.includes(text)` tells you
 * whether `text` is in it. Careful: 'ABC' is in it too! The name of a
 * letter key is one character long: `key.length === 1`.
 */
import { ALPHABET } from '../../src/games/wordguess/types.ts'

export function letterForKey(key: string): string | null {
  // TODO: replace this line.
  return null
}
