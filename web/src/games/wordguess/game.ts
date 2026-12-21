/**
 * The logic of Word Guess as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { ALPHABET, BLANK } from './types.ts'
import type { Entry, LetterState, Streak } from './types.ts'

/** The word as the player sees it: the letters found so far, and BLANK for every other one. */
export function maskedWord(word: string, guessed: readonly string[]): string {
  let shown = ''
  for (const letter of word) {
    shown += guessed.includes(letter) ? letter : BLANK
  }
  return shown
}

/** The capital letter a key on the keyboard stands for, or null for any other key. */
export function letterForKey(key: string): string | null {
  const letter = key.toUpperCase()
  return key.length === 1 && ALPHABET.includes(letter) ? letter : null
}

/** Whether the letter is not in the word. */
export function isMiss(word: string, letter: string): boolean {
  return !word.includes(letter)
}

/** The chances left: one less for every guessed letter that isn't in the word. */
export function missesLeft(
  word: string,
  guessed: readonly string[],
  chances: number,
): number {
  let left = chances
  for (const letter of guessed) {
    if (isMiss(word, letter)) left--
  }
  return left
}

/** The guessed letters with `letter` at the end, unless it was guessed already. */
export function addGuess(
  guessed: readonly string[],
  letter: string,
): readonly string[] {
  return guessed.includes(letter) ? guessed : [...guessed, letter]
}

/** How the key for `letter` looks: not tried yet, right or wrong. */
export function letterState(
  word: string,
  guessed: readonly string[],
  letter: string,
): LetterState {
  if (!guessed.includes(letter)) return 'unused'
  return isMiss(word, letter) ? 'wrong' : 'right'
}

/** Whether every letter of the word has been found. */
export function isWon(word: string, guessed: readonly string[]): boolean {
  return !maskedWord(word, guessed).includes(BLANK)
}

/** A random word, with its clue, from the list. */
export function pickWord(
  words: readonly Entry[],
  random: () => number = Math.random,
): Entry {
  return words[Math.floor(random() * words.length)]
}

/**
 * The streak after a game: one longer after a win, back to 0 after a loss.
 * The best is the longest one yet.
 */
export function streakAfter(streak: Streak, won: boolean): Streak {
  const current = won ? streak.current + 1 : 0
  return { current, best: Math.max(streak.best, current) }
}
