/**
 * Step 7: win the game
 *
 * Right now the game doesn't notice when you have found the word: it goes
 * on until the balloons are gone. This function tells it when you've won.
 *
 * Return true if every letter of `word` is in `guessed`, and false if one
 * or more are missing. Wrong letters in `guessed` don't matter.
 *
 *     isWon('CAT', ['T', 'X', 'A', 'C'])   --->   true
 *     isWon('CAT', ['C', 'A'])             --->   false    T is missing
 *     isWon('BANANA', ['N', 'A', 'B'])     --->   true
 *
 * Your `maskedWord` from step 1 can help: what does it give once every
 * letter is found? Or go through the letters of `word`, and return false
 * as soon as one isn't in `guessed`.
 */
import { BLANK } from '../../src/games/wordguess/types.ts'
import { maskedWord } from './step01-maskedWord.ts'

export function isWon(word: string, guessed: readonly string[]): boolean {
  // TODO: replace this line.
  return false
}
